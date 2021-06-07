use std::{
    path::PathBuf,
    sync::Arc,
    sync::{
        atomic::AtomicBool,
        atomic::{AtomicUsize, Ordering as AtomicOrdering},
    },
    thread::{self, JoinHandle},
    time::Instant,
};

use crossbeam_channel::{bounded, unbounded, Receiver, Sender};

use egui_glium::EguiGlium;
use futures::executor::ThreadPool;
use log::warn;

use glium::{
    glutin::{self, dpi::LogicalSize},
    glutin::{event::Event, event_loop::EventLoopProxy},
    implement_vertex, uniform, IndexBuffer, Program, Surface, VertexBuffer,
};

use taranaki_core::{
    base::vector::Vector2f,
    film::Film,
    renderer::{render, RenderJob},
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
    pub quit: bool,
    pub render_job_handle: Option<JoinHandle<()>>,
    pub render_job: Option<RenderJob>,
}

pub enum TnkiUserEvent {
    LoadNewScene(PathBuf),
    BlockProgress,
    Progress,
}

impl GuiConfig {
    fn new(render_job: RenderJob) -> Self {
        GuiConfig {
            quit: false,
            render_job_handle: None,
            render_job: Some(render_job),
        }
    }
}

impl Gui {
    pub fn run(render_job: RenderJob) {
        // Create the main winit event loop and build a window
        let event_loop = glium::glutin::event_loop::EventLoop::<TnkiUserEvent>::with_user_event();
        let wb = glium::glutin::window::WindowBuilder::new()
            .with_inner_size(glium::glutin::dpi::LogicalSize::new(
                render_job.film.resolution.x as f32 + LEFT_PANEL_MAX_WIDTH - 4.0,
                render_job.film.resolution.y as f32 + MENU_BAR_MAX_HEIGHT,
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

        let progress = Arc::new(AtomicUsize::new(0));

        // let (block_progress_sender, block_progress_receiver) = unbounded();

        let mut framebuffer_padding = Vector2f::zeros();

        let (program, _, plane_indices) =
            Self::prepare_framebuffer_program_and_data(&display, &framebuffer_padding);

        let mut rendered_texture = glium::texture::Texture2d::empty(
            &display,
            render_job.film.resolution.x as u32,
            render_job.film.resolution.y as u32,
        )
        .unwrap();

        let (tex_sender, tex_receiver) = bounded(1);

        let mut update_texture = true;
        let mut time = Instant::now();
        let mut texture_update_time = Instant::now();
        let mut frame_count = 0;
        let mut gui_config = GuiConfig::new(render_job);
        let mut active_film = None;

        // Setting up style of egui
        let mut egui = egui_glium::EguiGlium::new(&display);
        let mut new_style = (*egui.ctx().style()).clone();
        new_style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        egui.ctx().set_style(new_style);

        // Async Executor setup
        let executor = ThreadPool::new().unwrap();
        let event_loop_proxy = event_loop.create_proxy();

        event_loop.run(move |event, _, control_flow| {
            frame_count = frame_count + 1;
            if time.elapsed().as_secs_f32() >= 1.0 {
                println!("FPS : {}", frame_count);
                time = Instant::now();
                frame_count = 0;
            }

            let mut update_and_draw = || {
                let (needs_repaint, shapes) = Self::update_ui(
                    &display,
                    &mut egui,
                    &mut gui_config,
                    &mut framebuffer_padding,
                    &mut active_film,
                    render_should_stop.clone(),
                    progress.clone(),
                    &mut update_texture,
                    event_loop_proxy.clone(),
                    &executor,
                );

                Self::draw_frame(
                    &display,
                    &mut egui,
                    shapes,
                    &active_film,
                    &mut texture_update_time,
                    &mut update_texture,
                    tex_sender.clone(),
                    &tex_receiver,
                    &mut rendered_texture,
                    &framebuffer_padding,
                    &program,
                    &plane_indices,
                );

                *control_flow = if gui_config.quit {
                    glutin::event_loop::ControlFlow::Exit
                } else if needs_repaint {
                    display.gl_window().window().request_redraw();
                    glutin::event_loop::ControlFlow::Poll
                } else {
                    glutin::event_loop::ControlFlow::WaitUntil(
                        Instant::now() + std::time::Duration::from_nanos(33_333_334),
                    )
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
                    TnkiUserEvent::LoadNewScene(filename) => {
                        render_should_stop.store(true, AtomicOrdering::Relaxed);
                        gui_config
                            .render_job_handle
                            .take()
                            .map(thread::JoinHandle::join);
                        let aquired_render_job = gui_config.render_job.take().unwrap();
                        let mut output_filename = filename.clone();
                        output_filename.set_extension("exr");
                        active_film = None;
                        gui_config.render_job = Some(RenderJob::new(
                            filename,
                            output_filename,
                            aquired_render_job.single_threaded,
                            aquired_render_job.progressive,
                        ));
                    }
                    TnkiUserEvent::BlockProgress => {}
                    _ => {}
                },

                _ => (),
            }
        });
    }

    fn copy_texture(film: Arc<Film>, tex_sender: Sender<Vec<f32>>) {
        let data = film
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

        if let Err(err) = tex_sender.send(data) {
            println!("Couldn't send the texture: {}", err);
        }
    }

    fn update_ui(
        display: &glium::Display,
        egui: &mut EguiGlium,
        gui_config: &mut GuiConfig,
        framebuffer_padding: &mut Vector2f,
        active_film: &mut Option<Arc<Film>>,
        render_should_stop: Arc<AtomicBool>,
        progress: Arc<AtomicUsize>,
        update_texture: &mut bool,
        event_loop_proxy: EventLoopProxy<TnkiUserEvent>,
        executor: &ThreadPool,
    ) -> (bool, Vec<egui::epaint::ClippedShape>) {
        egui.begin_frame(&display);

        // if let Ok((_block_bounds, _thread_id)) = block_progress_receiver.try_recv() {
        // Update the actual progress
        // let processed = progress.load(AtomicOrdering::Relaxed);
        // if processed < num_blocks_samples {
        //     display.gl_window().window().set_title(
        //         format!(
        //             "Taranaki  {:.2}%",
        //             100.0 * processed as f32 / num_blocks_samples as f32
        //         )
        //         .as_ref(),
        //     )
        // } else {
        //     display.gl_window().window().set_title("Taranaki  ✔")
        // }
        // }

        egui::TopPanel::top("Menu and info").show(egui.ctx(), |ui| {
            ui.set_max_height(MENU_BAR_MAX_HEIGHT);
            egui::menu::bar(ui, |ui| {
                egui::menu::menu(ui, "File", |ui| {
                    ui.add_space(4.0);
                    ui.style_mut().spacing.item_spacing = egui::vec2(8.0, 3.0);

                    if ui.button(" 🗁 Open Scene ").clicked() {
                        let file_dialog = rfd::AsyncFileDialog::new()
                            .add_filter("taranaki", &["tnki"])
                            .set_parent(display.gl_window().window())
                            .pick_file();

                        executor.spawn_ok(async move {
                            if let Some(file_handle) = file_dialog.await {
                                event_loop_proxy
                                    .send_event(TnkiUserEvent::LoadNewScene(
                                        file_handle.path().to_path_buf(),
                                    ))
                                    .ok();
                            }
                        });
                    }
                    ui.separator();
                    if ui.button(" 💾 Save As.. ").clicked() {
                        warn!("TODO: we will need to keep the finished job to save the bitmap");
                    }
                    ui.add_space(2.0);
                });
                if let Some(render_job) = gui_config.render_job.as_ref() {
                    ui.centered_and_justified(|ui| {
                        ui.label(format!(
                            "Loaded Scene : {}",
                            render_job.scene_filename.display()
                        ));
                    });
                }
            });
            // Add a one pixel padding for esthetics
            framebuffer_padding.y = ui.min_rect().min.y + ui.min_rect().max.y + 1.0;
        });

        egui::SidePanel::left("Render Panel", LEFT_PANEL_MAX_WIDTH).show(egui.ctx(), |ui| {
            ui.add_space(2.0);

            ui.group(|ui| {
                ui.vertical_centered(|ui| {

                    ui.heading( "Scene Render");

                    ui.vertical_centered_justified(|ui| {
                        ui.vertical_centered_justified(|ui| {
                            ui.set_enabled(gui_config.render_job_handle.is_none());
                            if ui.button("▶ Start").clicked() {
                                if gui_config.render_job_handle.is_none() {
                                    let aquired_render_job =
                                        gui_config.render_job.take().unwrap();

                                    gui_config.render_job =
                                        Some(aquired_render_job.clone_and_clear_film());
                                    *active_film = Some(aquired_render_job.film.clone());

                                    render_should_stop
                                        .store(false, AtomicOrdering::Relaxed);
                                    let render_should_stop = render_should_stop.clone();
                                    let render_progress = progress.clone();
                                    // let render_block_progress_sender =
                                    //     block_progress_sender.clone();
                                    gui_config.render_job_handle =
                                        Some(std::thread::spawn(move || {
                                            render(
                                                aquired_render_job,
                                                render_should_stop,
                                                render_progress,
                                                // Some(render_block_progress_sender),
                                                None
                                            );
                                        }));
                                    *update_texture = true;
                                    progress.store(0, AtomicOrdering::Relaxed);
                                }
                            }
                        });
                        ui.vertical_centered_justified(|ui| {
                            ui.set_enabled(gui_config.render_job_handle.is_some());
                            if ui.button("⏹ Stop").clicked() {
                                if gui_config.render_job_handle.is_some() {
                                    render_should_stop.store(true, AtomicOrdering::Relaxed);
                                    gui_config
                                        .render_job_handle
                                        .take()
                                        .map(thread::JoinHandle::join);
                                }
                            }
                        });
                    });
                });

                ui.vertical_centered_justified(|ui| {
                    let num_blocks_samples = if let Some(render_job) = gui_config.render_job.as_ref(){
                        render_job.num_blocks_samples()
                    }else{
                        0
                    };
                    let processed = progress.load(AtomicOrdering::Relaxed);
                    let percentage = 100.0 * processed as f32 / num_blocks_samples as f32;

                    let (mut rect, _response) =
                        ui.allocate_at_least(egui::vec2(100.0, 20.0), egui::Sense::hover());
                    ui.painter().rect(
                        rect,
                        5.0,
                        egui::Color32::from_gray(64),
                        egui::Stroke::new(2.0, egui::Color32::WHITE),
                    );

                    if processed <= num_blocks_samples && percentage > 3.0 {
                        let underlying_width = rect.width();
                        rect.set_width(
                            underlying_width * processed as f32 / num_blocks_samples as f32,
                        );
                        ui.painter().rect(
                            rect,
                            5.0,
                            egui::Color32::from_rgb(42, 84, 50),
                            egui::Stroke::new(2.0, egui::Color32::WHITE),
                        );
                    }
                    if processed == num_blocks_samples{
                        gui_config
                            .render_job_handle
                            .take()
                            .map(thread::JoinHandle::join);
                    }
                    ui.label(format!("⏳ Progress : {:.2}% \t", percentage));
                });
            });

            ui.separator();

            if let Some(mut render_job) = gui_config.render_job.take(){
                let progressive = &mut render_job.progressive;
                egui::CollapsingHeader::new("Render Configuration")
                    .default_open(true)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label("Mode : ").on_hover_text(
                                "Changes the rendering mode to either progressive or batch for the next render.",
                            );
                            ui.selectable_value(progressive, true, "Progressive");
                            ui.selectable_value(progressive, false, "Batch");
                        });
                    });
                gui_config.render_job = Some(render_job);
            }

            ui.separator();

            ui.vertical_centered_justified(|ui| {
                if ui.button("❌ Quit").clicked() {
                    render_should_stop.store(true, AtomicOrdering::Relaxed);
                    gui_config
                        .render_job_handle
                        .take()
                        .map(thread::JoinHandle::join);
                    gui_config.quit = true;
                }
            });
            framebuffer_padding.x = ui.min_rect().min.x + ui.min_rect().max.x + 1.0;
        });

        egui.end_frame(&display)
    }

    fn draw_frame(
        display: &glium::Display,
        egui: &mut EguiGlium,
        shapes: Vec<egui::epaint::ClippedShape>,
        active_film: &Option<Arc<Film>>,
        texture_update_time: &mut Instant,
        update_texture: &mut bool,
        tex_sender: Sender<Vec<f32>>,
        tex_receiver: &Receiver<Vec<f32>>,
        rendered_texture: &mut glium::Texture2d,
        framebuffer_padding: &Vector2f,
        program: &Program,
        plane_indices: &IndexBuffer<u16>,
    ) {
        let mut frame = display.draw();

        let clear_color = egui::Rgba::from_gray(0.1);
        frame.clear_color(
            clear_color[0],
            clear_color[1],
            clear_color[2],
            clear_color[3],
        );

        // Check if we need to update the texture again and only do it if some time passed
        if texture_update_time.elapsed().as_nanos() > 33_333_334 && *update_texture {
            if let Some(film) = &active_film {
                let film_clone = film.clone();
                thread::spawn(move || {
                    Self::copy_texture(film_clone, tex_sender);
                });
            }
            // We block any further updates of the texture until job completion
            *update_texture = false;
            *texture_update_time = Instant::now();
        }

        // Check if we received the new texture yet and update if yes
        if let (Ok(data), Some(film)) = (tex_receiver.try_recv(), &active_film) {
            *rendered_texture = glium::texture::Texture2d::with_format(
                display,
                glium::texture::RawImage2d::from_raw_rgba(
                    data,
                    (film.resolution.x as u32, film.resolution.y as u32),
                ),
                glium::texture::UncompressedFloatFormat::F32F32F32F32,
                glium::texture::MipmapsOption::NoMipmap,
            )
            .unwrap();
            *update_texture = true;
        }

        // Get the rendered frame size to adjust rendered texture format
        let win_size = glium::glutin::dpi::PhysicalSize::new(
            display.gl_window().window().inner_size().width as f32,
            display.gl_window().window().inner_size().height as f32,
        )
        .to_logical(display.gl_window().window().scale_factor())
            as LogicalSize<f32>;

        // Paint the gui
        egui.paint(&display, &mut frame, shapes);

        // Draw the texture
        if let Some(film) = &active_film {
            frame
                .draw(
                    &Self::offseted_plane_vertex_buffer(&display,&framebuffer_padding),
                    plane_indices,
                    program,
                    &uniform! {
                        win_aspect_ratio: (win_size.width - framebuffer_padding.x) / (win_size.height-framebuffer_padding.y),
                        cam_aspect_ratio:  film.aspect_ratio,
                        tex: rendered_texture.sampled(),
                    }, //&glium::uniforms::EmptyUniforms,
                    &Default::default(),
                )
                .unwrap();
        }

        frame.finish().unwrap();
    }

    fn prepare_framebuffer_program_and_data(
        display: &glium::Display,
        framebuffer_padding: &Vector2f,
    ) -> (Program, VertexBuffer<VertexGl>, IndexBuffer<u16>) {
        // The program that creates
        let program = glium::Program::from_source(
            display,
            include_str!("../shaders/preview.vert"),
            include_str!("../shaders/preview_xyz.frag"),
            // include_str!("../shaders/preview.frag"),
            None,
        )
        .unwrap();

        let plane_indices = IndexBuffer::new(
            display,
            glium::index::PrimitiveType::TrianglesList,
            &[0, 1, 2, 2, 3, 0u16],
        )
        .unwrap();

        (
            program,
            Self::offseted_plane_vertex_buffer(&display, &framebuffer_padding),
            plane_indices,
        )
    }

    fn offseted_plane_vertex_buffer(
        display: &glium::Display,
        framebuffer_padding: &Vector2f,
    ) -> VertexBuffer<VertexGl> {
        // get window width in physical pixel size
        let win_size = Vector2f::new(
            display.gl_window().window().inner_size().width as f32,
            display.gl_window().window().inner_size().height as f32,
        );
        // scale to physical pixel size and compute offset
        let offset = display.gl_window().window().scale_factor() as f32
            * 2.0
            * framebuffer_padding.component_div(&win_size);

        VertexBuffer::new(
            display,
            &[
                VertexGl {
                    position: [1.0, 1.0 - offset.y], // top right
                    uv: [0.0, 0.0],
                },
                VertexGl {
                    position: [1.0, -1.0], // bottom right
                    uv: [0.0, 1.0],
                },
                VertexGl {
                    position: [-1.0 + offset.x, -1.0],
                    uv: [1.0, 1.0], // bottom left
                },
                VertexGl {
                    position: [-1.0 + offset.x, 1.0 - offset.y], // top left
                    uv: [1.0, 0.0],
                },
            ],
        )
        .unwrap()
    }
}
