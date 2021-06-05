use std::{
    sync::Arc,
    sync::{
        atomic::AtomicBool,
        atomic::{AtomicUsize, Ordering as AtomicOrdering},
    },
    thread::{self, JoinHandle},
    time::Instant,
};

use crossbeam_channel::{bounded, unbounded, Receiver, Sender};

use glium::{
    glutin::{self, dpi::LogicalSize, event::VirtualKeyCode},
    implement_vertex, uniform, IndexBuffer, Program, Surface, VertexBuffer,
};
use taranaki_core::{
    base::UInt,
    film::{Film, BLOCK_SIZE},
    renderer::{render, RenderJob},
    samplers::SamplerPlugin,
};
#[derive(Copy, Clone)]
struct VertexGl {
    position: [f32; 2],
    uv: [f32; 2],
}

implement_vertex!(VertexGl, position, uv);

const SIDE_PANEL_WIDTH: f32 = 250.0;

pub struct Gui;

pub struct GuiConfig {
    pub quit: bool,
    pub render_job_handle: Option<JoinHandle<()>>,
    pub render_job: Option<RenderJob>,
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
        // 1. The **winit::EventsLoop** for handling events.
        let events_loop = glium::glutin::event_loop::EventLoop::new();
        // 2. Parameters for building the Window.
        let wb = glium::glutin::window::WindowBuilder::new()
            .with_inner_size(glium::glutin::dpi::LogicalSize::new(
                render_job.film.resolution.x as f32 + SIDE_PANEL_WIDTH,
                render_job.film.resolution.y as f32,
            ))
            .with_title("Taranaki");
        // 3. Parameters for building the OpenGL context.
        let cb = glium::glutin::ContextBuilder::new()
            .with_depth_buffer(0)
            .with_srgb(true)
            .with_stencil_buffer(0)
            .with_vsync(true);
        // 4. Build the Display with the given window and OpenGL context parameters and register the
        //    window with the events_loop.
        let display = glium::Display::new(wb, cb, &events_loop).unwrap();

        let render_should_stop = Arc::new(AtomicBool::new(false));

        let ctrlhandler_should_stop = render_should_stop.clone();

        ctrlc::set_handler(move || {
            ctrlhandler_should_stop.store(true, AtomicOrdering::Relaxed);
        })
        .unwrap();

        let progress = Arc::new(AtomicUsize::new(0));

        let (block_progress_sender, block_progress_receiver) = unbounded();

        // Compute total number of blocks
        let num_blocks_samples = (render_job
            .film
            .sampling_bounds
            .extent()
            .fold(1, |acc, val| {
                acc * ((val as UInt + BLOCK_SIZE - 1) / BLOCK_SIZE)
            })
            * render_job.scene.sampler.sample_count()) as usize;

        let (program, plane_vertex_buffer, plane_indices) = Self::prepare_render_frame(&display);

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

        // Setting up style of egui
        let mut egui = egui_glium::EguiGlium::new(&display);
        let mut new_style = (*egui.ctx().style()).clone();
        new_style.spacing.item_spacing = egui::vec2(8.0, 6.0); 
        egui.ctx().set_style(new_style);

        let mut active_film = None;

        events_loop.run(move |event, _, control_flow| {
            frame_count = frame_count + 1;
            if time.elapsed().as_secs_f32() >= 1.0 {
                println!("FPS : {}", frame_count);
                time = Instant::now();
                frame_count = 0;
            }

            let mut redraw = || {
                egui.begin_frame(&display);

                if let Ok((block_bounds, thread_id)) = block_progress_receiver.try_recv() {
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
                }

                egui::SidePanel::left("Render Panel", SIDE_PANEL_WIDTH).show(egui.ctx(), |ui| {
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
                                            active_film = Some(aquired_render_job.film.clone());

                                            render_should_stop
                                                .store(false, AtomicOrdering::Relaxed);
                                            let render_should_stop = render_should_stop.clone();
                                            let render_progress = progress.clone();
                                            let render_block_progress_sender =
                                                block_progress_sender.clone();
                                            gui_config.render_job_handle =
                                                Some(std::thread::spawn(move || {
                                                    render(
                                                        aquired_render_job,
                                                        render_should_stop,
                                                        render_progress,
                                                        Some(render_block_progress_sender),
                                                    );
                                                }));
                                            update_texture = true;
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
                            ui.label(format!("⏳ Progress : {:.2}% \t", percentage));
                            if processed == num_blocks_samples {
                                gui_config
                                    .render_job_handle
                                    .take()
                                    .map(thread::JoinHandle::join);
                            }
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
                                    );;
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
                });

                let (needs_repaint, shapes) = egui.end_frame(&display);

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

                {
                    let mut frame = display.draw();

                    let clear_color = egui::Rgba::from_gray(0.1);
                    frame.clear_color(
                        clear_color[0],
                        clear_color[1],
                        clear_color[2],
                        clear_color[3],
                    );

                    // Check if we need to update the texture again and only do it if some time passed
                    if texture_update_time.elapsed().as_nanos() > 33_333_334 && update_texture {
                        if let Some(film) = &active_film {
                            let film_clone = film.clone();
                            let tex_sender = tex_sender.clone();
                            thread::spawn(move || {
                                Self::copy_texture(film_clone, tex_sender);
                            });
                        }
                        // We block any further updates of the texture until job completion
                        update_texture = false;
                        texture_update_time = Instant::now();
                    }

                    // Check if we received the new texture yet and update if yes
                    if let (Ok(data), Some(film)) = (tex_receiver.try_recv(), &active_film) {
                        rendered_texture = glium::texture::Texture2d::with_format(
                            &display,
                            glium::texture::RawImage2d::from_raw_rgba(
                                data,
                                (film.resolution.x as u32, film.resolution.y as u32),
                            ),
                            glium::texture::UncompressedFloatFormat::F32F32F32F32,
                            glium::texture::MipmapsOption::NoMipmap,
                        )
                        .unwrap();
                        update_texture = true;
                    }

                    // Get the rendered frame size to adjust rendered texture format
                    let win_size = glium::glutin::dpi::PhysicalSize::new(
                        display.gl_window().window().inner_size().width as f32,
                        display.gl_window().window().inner_size().height as f32,
                    ).to_logical(display.gl_window().window().scale_factor()) as LogicalSize<f32>;

                    // Paint the gui
                    egui.paint(&display, &mut frame, shapes);

                    // Draw the texture
                    if let Some(film) = &active_film {
                        frame
                            .draw(
                                &Self::offseted_plane_vertex_buffer(&display),
                                &plane_indices,
                                &program,
                                &uniform! {
                                    win_aspect_ratio: (win_size.width - SIDE_PANEL_WIDTH) / win_size.height,
                                    cam_aspect_ratio:  film.aspect_ratio,
                                    tex: rendered_texture.sampled(),
                                }, //&glium::uniforms::EmptyUniforms,
                                &Default::default(),
                            )
                            .unwrap();
                    }

                    frame.finish().unwrap();
                }
            };

            match event {
                // Platform-dependent event handlers to workaround a winit bug
                // See: https://github.com/rust-windowing/winit/issues/987
                // See: https://github.com/rust-windowing/winit/issues/1619
                glutin::event::Event::RedrawEventsCleared if cfg!(windows) => redraw(),
                glutin::event::Event::RedrawRequested(_) if !cfg!(windows) => redraw(),

                glutin::event::Event::WindowEvent { event, .. } => {
                    egui.on_event(event, control_flow);
                    display.gl_window().window().request_redraw(); // TODO: ask egui if the events warrants a repaint instead
                }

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

    fn prepare_render_frame(
        display: &glium::Display,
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
            Self::offseted_plane_vertex_buffer(&display),
            plane_indices,
        )
    }

    fn offseted_plane_vertex_buffer(display: &glium::Display) -> VertexBuffer<VertexGl> {
        let win_width = display.gl_window().window().inner_size().width as f32;
        let offset =
            2.0 * SIDE_PANEL_WIDTH * display.gl_window().window().scale_factor() as f32 / win_width;

        VertexBuffer::new(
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
                    position: [-1.0 + offset, -1.0],
                    uv: [1.0, 1.0], // bottom left
                },
                VertexGl {
                    position: [-1.0 + offset, 1.0], // top left
                    uv: [1.0, 0.0],
                },
            ],
        )
        .unwrap()
    }
}
