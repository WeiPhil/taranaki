use egui_glium::EguiGlium;
use futures::executor::ThreadPool;
use log::{error, warn};
use std::collections::HashMap;
use std::{
    sync::Arc,
    sync::{atomic::AtomicBool, atomic::Ordering as AtomicOrdering},
    thread::{JoinHandle, ThreadId},
    time::{Duration, Instant},
};

use glium::{
    glutin::{self, dpi::LogicalSize},
    glutin::{event::Event, event_loop::EventLoopProxy},
    implement_vertex, uniform, IndexBuffer, Program, Surface, VertexBuffer,
};

use taranaki_core::{
    base::vector::Vector2f,
    film::Film,
    renderer::{render, RenderJob, TnkiEvent},
    samplers::SamplerPlugin,
};

#[derive(Copy, Clone)]
struct VertexGl {
    position: [f32; 2],
    uv: [f32; 2],
}

implement_vertex!(VertexGl, position, uv);

// These are SOFT max used to estimate the offset of the framebuffer at start
const LEFT_PANEL_MAX_WIDTH: f32 = 250.0;
const MENU_BAR_MAX_HEIGHT: f32 = 20.0;

pub struct Gui;

pub struct GuiConfig {
    pub should_quit: bool,
    pub render_jobs: Vec<RenderJob>,
    pub active_render_job: Option<(Arc<RenderJob>, JoinHandle<()>)>,
    pub last_film: Option<Film>,
    pub progress_num_blocks_samples: Option<usize>,
}

impl GuiConfig {
    fn new(render_jobs: Vec<RenderJob>) -> Self {
        GuiConfig {
            should_quit: false,
            render_jobs: render_jobs,
            active_render_job: None,
            last_film: None,
            progress_num_blocks_samples: None,
        }
    }

    /// Returns a reference to current render job's film if any or the last completed one
    pub fn active_film(&self) -> Option<&Film> {
        if let Some((active_job, _)) = self.active_render_job.as_ref() {
            Some(active_job.film())
        } else if let Some(film) = &self.last_film {
            Some(film)
        } else {
            None
        }
    }
}

impl Gui {
    pub fn run(render_job: RenderJob) {
        // Create the main winit event loop and build a window
        let event_loop = glium::glutin::event_loop::EventLoop::<TnkiEvent>::with_user_event();
        let wb = glium::glutin::window::WindowBuilder::new()
            .with_inner_size(glium::glutin::dpi::LogicalSize::new(
                render_job.film().resolution.x as f32 + LEFT_PANEL_MAX_WIDTH - 4.0,
                render_job.film().resolution.y as f32 + MENU_BAR_MAX_HEIGHT,
            ))
            .with_title("Taranaki");
        // Create the opengl context
        let cb = glium::glutin::ContextBuilder::new()
            .with_depth_buffer(0)
            .with_srgb(true)
            .with_stencil_buffer(0)
            .with_vsync(true);
        // Build the Display with the given window and OpenGL context parameters and register the
        // window with the events_loop.
        let display = glium::Display::new(wb, cb, &event_loop).unwrap();

        let render_should_stop = Arc::new(AtomicBool::new(false));

        let ctrlhandler_should_stop = render_should_stop.clone();

        ctrlc::set_handler(move || {
            ctrlhandler_should_stop.store(true, AtomicOrdering::Relaxed);
        })
        .unwrap();

        // Render texture program, and buffer
        let mut render_texture_padding = Vector2f::zeros();
        let render_texture_draw_data = Self::render_texture_program_and_index_buffer(&display);
        let mut render_texture = glium::texture::Texture2d::empty(
            &display,
            render_job.film().resolution.x as u32,
            render_job.film().resolution.y as u32,
        )
        .unwrap();
        let mut update_render_texture = true;
        let mut render_texture_update_time = Instant::now();

        // Progress quads program and index buffer
        let mut progress = 0;
        let progress_quad_draw_data = Self::progress_quad_program_and_buffers(&display);
        let mut progress_quads_transforms = HashMap::new();

        let mut gui_config = GuiConfig::new(vec![render_job]);
        // Uncomment for FPS count
        // let mut time = Instant::now();
        // let mut frame_count = 0;

        // Setting up style of egui
        let mut egui = egui_glium::EguiGlium::new(&display);
        let mut new_style = (*egui.ctx().style()).clone();
        new_style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        egui.ctx().set_style(new_style);

        // Async Executor setup
        let executor = ThreadPool::new().unwrap();
        let event_loop_proxy = event_loop.create_proxy();

        event_loop.run(move |event, _, control_flow| {
            // Uncomment for FPS count
            // frame_count = frame_count + 1;
            // if time.elapsed().as_secs_f32() >= 1.0 {
            //     println!("FPS : {}", frame_count);
            //     time = Instant::now();
            //     frame_count = 0;
            // }

            let mut update_and_draw = || {
                let (needs_repaint, shapes) = Self::update_ui(
                    &display,
                    &mut egui,
                    &mut gui_config,
                    &mut render_texture_padding,
                    &mut update_render_texture,
                    render_should_stop.clone(),
                    &mut progress,
                    event_loop_proxy.clone(),
                    &executor,
                );

                Self::draw_frame(
                    &display,
                    &mut egui,
                    shapes,
                    gui_config.active_film(),
                    &mut render_texture,
                    &render_texture_padding,
                    &render_texture_draw_data,
                    &progress_quad_draw_data,
                    &progress_quads_transforms,
                );

                *control_flow = if gui_config.should_quit {
                    glutin::event_loop::ControlFlow::Exit
                } else if needs_repaint {
                    display.gl_window().window().request_redraw();
                    glutin::event_loop::ControlFlow::Poll
                } else {
                    glutin::event_loop::ControlFlow::Wait
                };
            };

            match event {
                // Platform-dependent event handlers to workaround a winit bug
                // See: https://github.com/rust-windowing/winit/issues/987
                // See: https://github.com/rust-windowing/winit/issues/1619
                Event::RedrawEventsCleared if cfg!(windows) => update_and_draw(),
                Event::RedrawRequested(_) if !cfg!(windows) => update_and_draw(),

                Event::WindowEvent { event, .. } => {
                    egui.on_event(event, control_flow);
                    display.gl_window().window().request_redraw(); // TODO: ask egui if the events warrants a repaint instead
                }
                Event::UserEvent(tnki_event) => match tnki_event {
                    TnkiEvent::LoadNewScene(filename) => {
                        // TODO : Add to the list instead of killing the previous render
                        render_should_stop.store(true, AtomicOrdering::Relaxed);
                        gui_config
                            .active_render_job
                            .take()
                            .map(|(_, handle)| handle.join());
                        let mut output_filename = filename.clone();
                        output_filename.set_extension("exr");
                        gui_config.render_jobs.push(RenderJob::new(
                            filename,
                            output_filename,
                            false,
                        ));
                    }
                    TnkiEvent::TextureUpdate(render_texture_data) => {
                        if let Some(film) = gui_config.active_film() {
                            render_texture = glium::texture::Texture2d::with_format(
                                &display,
                                glium::texture::RawImage2d::from_raw_rgba(
                                    render_texture_data,
                                    (film.resolution.x as u32, film.resolution.y as u32),
                                ),
                                glium::texture::UncompressedFloatFormat::F32F32F32F32,
                                glium::texture::MipmapsOption::NoMipmap,
                            )
                            .unwrap();
                        }
                        render_texture_update_time = Instant::now();
                        update_render_texture = true;
                        display.gl_window().window().request_redraw();
                    }
                    TnkiEvent::InProgress((bbox, thread_id)) => {
                        if let Some(film) = gui_config.active_film() {
                            // println!("bbox {:?}",bbox);
                            let extent = bbox.extent();
                            let quad_scale = Vector2f::new(
                                extent.x as f32 / film.resolution.x as f32,
                                extent.y as f32 / film.resolution.y as f32,
                            );
                            let quad_translate = Vector2f::new(
                                -1.0 + (quad_scale.x * 0.5
                                    + bbox.min.x as f32 / film.resolution.x as f32)
                                    * 2.0,
                                -1.0 + (quad_scale.y * 0.5
                                    + bbox.min.y as f32 / film.resolution.y as f32)
                                    * 2.0,
                            );
                            #[rustfmt::skip]
                            progress_quads_transforms.insert(
                                thread_id,
                                [
                                    [quad_scale.x, 0.0, 0.0, 0.0],
                                    [0.0, quad_scale.y, 0.0, 0.0],
                                    [0.0, 0.0, 1.0, 0.0],
                                    [quad_translate.x, -quad_translate.y, 0.0, 1.0f32],
                                ],
                            );

                            display.gl_window().window().request_redraw();
                        }
                    }
                    TnkiEvent::BlockFinished((samples_per_block, thread_id)) => {
                        progress_quads_transforms.remove(&thread_id);
                        progress += samples_per_block;
                        // Check if enough time passed to update the render texture again
                        if update_render_texture
                            && render_texture_update_time.elapsed() > Duration::from_millis(34)
                        {
                            if let Some((active_render_job, _)) =
                                gui_config.active_render_job.as_ref()
                            {
                                let event_loop_proxy = event_loop_proxy.clone();
                                let active_render_job_ref = active_render_job.clone();
                                executor.spawn_ok(async move {
                                    let texture_data = active_render_job_ref
                                        .film()
                                        .pixel_data()
                                        .iter()
                                        .flat_map(|pixel| match pixel.try_read() {
                                            Some(pix_mut) => vec![
                                                pix_mut.radiance_estimate.x as f32,
                                                pix_mut.radiance_estimate.y as f32,
                                                pix_mut.radiance_estimate.z as f32,
                                                pix_mut.filter_weights as f32,
                                            ],
                                            _ => vec![0.0, 0.0, 0.0, 0.0],
                                        })
                                        .collect::<Vec<f32>>();

                                    event_loop_proxy
                                        .send_event(TnkiEvent::TextureUpdate(texture_data))
                                        .ok();
                                });
                                update_render_texture = false;
                            }
                        }

                        display.gl_window().window().request_redraw();
                    }
                    TnkiEvent::EndRenderJob => {
                        render_should_stop.store(true, AtomicOrdering::Relaxed);
                        if let Some(film) = gui_config.active_film() {
                            // Do a last (blocking) read of the film without try_lock
                            // to guarantee a correct framebuffer
                            let texture_data = film
                                .pixel_data()
                                .iter()
                                .flat_map(|pixel| {
                                    let pixel = pixel.read();
                                    vec![
                                        pixel.radiance_estimate.x as f32,
                                        pixel.radiance_estimate.y as f32,
                                        pixel.radiance_estimate.z as f32,
                                        pixel.filter_weights as f32,
                                    ]
                                })
                                .collect::<Vec<f32>>();

                            render_texture = glium::texture::Texture2d::with_format(
                                &display,
                                glium::texture::RawImage2d::from_raw_rgba(
                                    texture_data,
                                    (film.resolution.x as u32, film.resolution.y as u32),
                                ),
                                glium::texture::UncompressedFloatFormat::F32F32F32F32,
                                glium::texture::MipmapsOption::NoMipmap,
                            )
                            .unwrap();

                            render_texture_update_time = Instant::now();
                            update_render_texture = true;
                            display.gl_window().window().request_redraw();
                        }
                        progress_quads_transforms.clear();
                        if let Some((ended_job, job_handle)) = gui_config.active_render_job.take() {
                            if let Err(err) = job_handle.join() {
                                error!(
                                    "Something went wrong while ending the render job {:?}",
                                    err
                                );
                            }
                            // Clone the film of the ended job and keep for further saving/editting as needed
                            match Arc::try_unwrap(ended_job) {
                                Ok(mut render_job) =>{
                                    gui_config.last_film = Some((*render_job.film()).clone_with_data());
                                    render_job.film_mut().clear();
                                    gui_config.render_jobs.push(render_job);
                                },
                                Err(render_job) =>{
                                    warn!("Cannot put back the terminated job on the list of jobs : There are more than one reference to the completed render job");
                                    gui_config.last_film = Some((*render_job.film()).clone());
                                }
                            }

                        }
                    }
                    _ => {}
                },

                _ => (),
            }
        });
    }

    fn update_ui(
        display: &glium::Display,
        egui: &mut EguiGlium,
        gui_config: &mut GuiConfig,
        render_texture_padding: &mut Vector2f,
        update_render_texture: &mut bool,
        render_should_stop: Arc<AtomicBool>,
        progress: &mut usize,
        event_loop_proxy: EventLoopProxy<TnkiEvent>,
        executor: &ThreadPool,
    ) -> (bool, Vec<egui::epaint::ClippedShape>) {
        egui.begin_frame(&display);

        egui::TopPanel::top("Menu and info").show(egui.ctx(), |ui| {
            ui.set_max_height(MENU_BAR_MAX_HEIGHT);
            egui::menu::bar(ui, |ui| {
                egui::menu::menu(ui, "File", |ui| {
                    ui.add_space(4.0);
                    ui.style_mut().spacing.item_spacing = egui::vec2(8.0, 3.0);

                    if ui.button(" 🗁 Open Scene ").clicked() {
                        let event_loop_proxy = event_loop_proxy.clone();
                        Self::open_scene(executor, event_loop_proxy);
                    }
                    ui.separator();
                    if ui.button(" 💾 Save As.. ").clicked() {
                        warn!("TODO: we will need to keep the finished job to save the bitmap");
                    }
                    ui.add_space(2.0);
                });
                // TODO : add a ui list with the loaded scenes and only show the selected one
                if let Some(render_job) = gui_config.render_jobs.first() {
                    ui.centered_and_justified(|ui| {
                        ui.label(format!(
                            "Loaded Scene : {}",
                            render_job.scene_filename.display()
                        ));
                    });
                }
            });
            // Add a one pixel padding for esthetics
            render_texture_padding.y = ui.min_rect().min.y + ui.min_rect().max.y + 1.0;
        });

        egui::SidePanel::left("Render Panel", LEFT_PANEL_MAX_WIDTH).show(egui.ctx(), |ui| {
            ui.add_space(2.0);

            ui.group(|ui| {
                ui.vertical_centered(|ui| {
                    ui.heading("Scene Render");

                    ui.vertical_centered_justified(|ui| {
                        ui.vertical_centered_justified(|ui| {
                            ui.set_enabled(gui_config.active_render_job.is_none());
                            if ui.button("▶ Start").clicked() {
                                if gui_config.active_render_job.is_none()
                                    && !gui_config.render_jobs.is_empty()
                                {
                                    // Make sure we reset the stop flag
                                    render_should_stop.store(false, AtomicOrdering::Relaxed);

                                    // TODO : We just take the first, make this dependent on the selected scene when we add this feature
                                    let active_render_job =
                                        Arc::new(gui_config.render_jobs.pop().unwrap());
                                    // We only update this when we start a render to keep the last progress on screen
                                    gui_config.progress_num_blocks_samples =
                                        Some(active_render_job.num_blocks_samples());
                                    // Clone the needed references
                                    let render_should_stop = render_should_stop.clone();
                                    let event_loop_proxy = event_loop_proxy.clone();
                                    let render_job = active_render_job.clone();
                                    let render_job_handle = std::thread::spawn(move || {
                                        render(
                                            render_job,
                                            render_should_stop,
                                            None,
                                            Some(event_loop_proxy),
                                        );
                                    });
                                    gui_config.active_render_job =
                                        Some((active_render_job, render_job_handle));
                                    *update_render_texture = true;
                                    *progress = 0;
                                }
                            }
                        });
                        ui.vertical_centered_justified(|ui| {
                            ui.set_enabled(gui_config.active_render_job.is_some());
                            if ui.button("⏹ Stop").clicked() {
                                if gui_config.active_render_job.is_some() {
                                    event_loop_proxy.send_event(TnkiEvent::EndRenderJob).ok();
                                }
                            }
                        });
                    });
                });

                ui.vertical_centered_justified(|ui| {
                    if let Some(num_blocks_samples) = gui_config.progress_num_blocks_samples {
                        let percentage = 100.0 * *progress as f32 / num_blocks_samples as f32;

                        let (mut rect, _response) =
                            ui.allocate_at_least(egui::vec2(100.0, 20.0), egui::Sense::hover());
                        ui.painter().rect(
                            rect,
                            5.0,
                            egui::Color32::from_gray(64),
                            egui::Stroke::new(2.0, egui::Color32::WHITE),
                        );

                        if *progress <= num_blocks_samples && percentage > 3.0 {
                            let underlying_width = rect.width();
                            rect.set_width(
                                underlying_width * *progress as f32 / num_blocks_samples as f32,
                            );
                            ui.painter().rect(
                                rect,
                                5.0,
                                egui::Color32::from_rgb(42, 84, 50),
                                egui::Stroke::new(2.0, egui::Color32::WHITE),
                            );
                        }
                        ui.label(format!("⏳ Progress : {:.2}% \t", percentage));
                    } else {
                        let (rect, _response) =
                            ui.allocate_at_least(egui::vec2(100.0, 20.0), egui::Sense::hover());
                        ui.painter().rect(
                            rect,
                            5.0,
                            egui::Color32::from_gray(64),
                            egui::Stroke::new(2.0, egui::Color32::WHITE),
                        );
                        ui.label("⏳ Progress : 0.0% \t");
                    };
                });
            });

            ui.separator();

            egui::CollapsingHeader::new("Render Configuration")
                .default_open(true)
                .show(ui, |ui| {
                    if let Some(render_job) = gui_config.render_jobs.first_mut() {
                        ui.set_enabled(true);
                        let mut samples_per_progression =
                            render_job.scene.sampler.samples_per_progression();
                        let sample_count = render_job.scene.sampler.sample_count();

                        ui.horizontal(|ui| {
                            ui.label("Samples per progression: ").on_hover_text(
                                "Changes the number of samples per pixel used per iteration.",
                            );
                            ui.add(
                                egui::DragValue::new(&mut samples_per_progression)
                                    .speed(0.5)
                                    .clamp_range(1..=sample_count),
                            );
                            render_job.set_samples_per_progression(samples_per_progression);
                        });
                    } else if let Some((active_job, _)) = &gui_config.active_render_job {
                        ui.set_enabled(false);
                        let mut samples_per_progression =
                            active_job.scene.sampler.samples_per_progression();
                        ui.horizontal(|ui| {
                            ui.label("Samples per progression: ");
                            ui.add(egui::DragValue::new(&mut samples_per_progression).speed(0.5));
                        });
                    } else {
                        ui.set_enabled(false);
                    }
                });

            ui.separator();

            if ui.button("Replace with Diffuse").clicked() {
                if let Some(render_job) = gui_config.render_jobs.first_mut() {
                    render_job.set_testing(2.0).unwrap();
                }
            }

            ui.separator();

            ui.vertical_centered_justified(|ui| {
                if ui.button("❌ Quit").clicked() {
                    render_should_stop.store(true, AtomicOrdering::Relaxed);
                    gui_config
                        .active_render_job
                        .take()
                        .map(|(_, handle)| handle.join());
                    gui_config.should_quit = true;
                }
            });
            render_texture_padding.x = ui.min_rect().min.x + ui.min_rect().max.x + 1.0;
        });

        egui.end_frame(&display)
    }

    // Both native_dialog and rdf are multi-plateform however both have some downsides.
    // On linux system rfd uses gtk which is a huge dependency, native-dialog does not rely on gtk
    // Unfortunately, macos file-dialogs have to be asyncronous due to an issue in winit and only
    // rfd offers async file dialog
    #[cfg(target_os = "linux")]
    fn open_scene(executor: &ThreadPool, event_loop_proxy: EventLoopProxy<TnkiEvent>) {
        let file_dialog = native_dialog::FileDialog::new()
            .add_filter("taranaki", &["tnki"])
            .show_open_single_file();
        executor.spawn_ok(async move {
            if let Ok(Some(file_handle)) = file_dialog {
                event_loop_proxy
                    .send_event(TnkiEvent::LoadNewScene(file_handle))
                    .ok();
            }
        });
    }

    #[cfg(not(target_os = "linux"))]
    fn open_scene(executor: &ThreadPool, event_loop_proxy: EventLoopProxy<TnkiEvent>) {
        let file_dialog = rfd::AsyncFileDialog::new()
            .add_filter("taranaki", &["tnki"])
            .pick_file();
        executor.spawn_ok(async move {
            if let Some(file_handle) = file_dialog.await {
                event_loop_proxy
                    .send_event(TnkiEvent::LoadNewScene(file_handle.path().to_path_buf()))
                    .ok();
            }
        });
    }

    fn draw_frame(
        display: &glium::Display,
        egui: &mut EguiGlium,
        shapes: Vec<egui::epaint::ClippedShape>,
        active_film: Option<&Film>,
        render_texture: &mut glium::Texture2d,
        render_texture_padding: &Vector2f,
        render_texture_draw_data: &(Program, VertexBuffer<VertexGl>, IndexBuffer<u16>),
        progress_quad_draw_data: &(Program, VertexBuffer<VertexGl>, IndexBuffer<u16>),
        progress_quads_transforms: &HashMap<ThreadId, [[f32; 4]; 4]>,
    ) {
        let mut frame = display.draw();

        let clear_color = egui::Rgba::from_gray(0.1);
        frame.clear_color(
            clear_color[0],
            clear_color[1],
            clear_color[2],
            clear_color[3],
        );

        // Get the rendered frame size to adjust rendered texture format
        let win_size = glium::glutin::dpi::PhysicalSize::new(
            display.gl_window().window().inner_size().width as f32,
            display.gl_window().window().inner_size().height as f32,
        )
        .to_logical(display.gl_window().window().scale_factor())
            as LogicalSize<f32>;

        // Draw the render texture and the progress quads
        if let Some(film) = active_film {
            let (scale_x, scale_y) = (
                (win_size.width - render_texture_padding.x) / win_size.width,
                (win_size.height - render_texture_padding.y) / win_size.height,
            );
            let (offset_x, offset_y) = (
                render_texture_padding.x / win_size.width,
                render_texture_padding.y / win_size.height,
            );

            let win_aspect_ratio = (win_size.width - render_texture_padding.x)
                / (win_size.height - render_texture_padding.y);

            #[rustfmt::skip]
            let to_frame = if win_aspect_ratio > film.aspect_ratio{
                [[(win_size.height-render_texture_padding.y)/win_size.width * film.aspect_ratio, 0.0, 0.0, 0.0],
                [0.0, scale_y, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [offset_x, -offset_y, 0.0, 1.0f32]]
            }else{
                [[scale_x, 0.0, 0.0, 0.0],
                [0.0, 1.0/win_size.height / film.aspect_ratio * (win_size.width - render_texture_padding.x), 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [offset_x, -offset_y, 0.0, 1.0f32]]
            };

            frame
                .draw(
                    &render_texture_draw_data.1,
                    &render_texture_draw_data.2,
                    &render_texture_draw_data.0,
                    &uniform! {
                        tex: render_texture.sampled(),
                        to_frame: to_frame
                    },
                    &Default::default(),
                )
                .unwrap();

            // Draw the quads
            let lines_draw_params = glium::DrawParameters {
                polygon_mode: glium::PolygonMode::Line,
                line_width: Some(2.0),
                ..Default::default()
            };

            for (_, &quad_transform) in progress_quads_transforms {
                frame
                    .draw(
                        &progress_quad_draw_data.1,
                        &progress_quad_draw_data.2,
                        &progress_quad_draw_data.0,
                        &uniform! {
                            quad_transform: quad_transform,
                            to_frame: to_frame,
                        },
                        &lines_draw_params,
                    )
                    .unwrap();
            }
        }

        // Paint the gui
        egui.paint(&display, &mut frame, shapes);

        frame.finish().unwrap();
    }

    fn render_texture_program_and_index_buffer(
        display: &glium::Display,
    ) -> (Program, VertexBuffer<VertexGl>, IndexBuffer<u16>) {
        // The program that creates
        let render_texture_program = glium::Program::from_source(
            display,
            include_str!("../shaders/preview.vert"),
            include_str!("../shaders/preview_xyz.frag"),
            // include_str!("../shaders/preview.frag"),
            None,
        )
        .unwrap();

        let render_texture_vertex_buffer = VertexBuffer::new(
            display,
            &[
                VertexGl {
                    position: [1.0, 1.0], // top right
                    uv: [0.0, 0.0],
                },
                VertexGl {
                    position: [1.0, -1.0], // bottom right
                    uv: [0.0, 1.0],
                },
                VertexGl {
                    position: [-1.0, -1.0],
                    uv: [1.0, 1.0], // bottom left
                },
                VertexGl {
                    position: [-1.0, 1.0], // top left
                    uv: [1.0, 0.0],
                },
            ],
        )
        .unwrap();

        let render_texture_index_buffer = IndexBuffer::new(
            display,
            glium::index::PrimitiveType::TrianglesList,
            &[0, 1, 2, 2, 3, 0u16],
        )
        .unwrap();

        (
            render_texture_program,
            render_texture_vertex_buffer,
            render_texture_index_buffer,
        )
    }

    fn progress_quad_program_and_buffers(
        display: &glium::Display,
    ) -> (Program, VertexBuffer<VertexGl>, IndexBuffer<u16>) {
        let progress_quad_program = glium::Program::from_source(
            display,
            include_str!("../shaders/progress_quad.vert"),
            include_str!("../shaders/progress_quad.frag"),
            None,
        )
        .unwrap();

        let progress_quad_vertex_buffer = VertexBuffer::new(
            display,
            &[
                VertexGl {
                    position: [1.0, 1.0], // top right
                    uv: [0.0, 0.0],
                },
                VertexGl {
                    position: [1.0, -1.0], // bottom right
                    uv: [0.0, 1.0],
                },
                VertexGl {
                    position: [-1.0, -1.0],
                    uv: [1.0, 1.0], // bottom left
                },
                VertexGl {
                    position: [-1.0, 1.0], // top left
                    uv: [1.0, 0.0],
                },
            ],
        )
        .unwrap();

        let progress_quad_index_buffer = IndexBuffer::new(
            display,
            glium::index::PrimitiveType::LineStrip,
            &[0, 1, 2, 3, 0u16],
        )
        .unwrap();

        (
            progress_quad_program,
            progress_quad_vertex_buffer,
            progress_quad_index_buffer,
        )
    }
}
