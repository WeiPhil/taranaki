use std::{
    sync::Arc,
    sync::{
        atomic::AtomicBool,
        atomic::{AtomicUsize, Ordering as AtomicOrdering},
        mpsc::{self, Sender},
    },
    thread,
    time::Instant,
};

use glium::{
    glutin::{self, event::VirtualKeyCode},
    implement_vertex, uniform, IndexBuffer, Program, Surface, VertexBuffer,
};

use taranaki_core::{
    base::UInt,
    film::{Film, Pixel, BLOCK_SIZE},
    renderer::{render, RenderConfiguration},
    samplers::SamplerPlugin,
    scene::Scene,
};

#[derive(Copy, Clone)]
struct VertexGl {
    position: [f32; 2],
    uv: [f32; 2],
}

implement_vertex!(VertexGl, position, uv);

pub struct Gui;

impl Gui {
    pub fn run(scene: Scene, film: Arc<Film>, config: RenderConfiguration) {
        // 1. The **winit::EventsLoop** for handling events.
        let events_loop = glium::glutin::event_loop::EventLoop::new();
        // 2. Parameters for building the Window.
        let wb = glium::glutin::window::WindowBuilder::new()
            .with_inner_size(glium::glutin::dpi::LogicalSize::new(
                film.resolution.x as f32,
                film.resolution.y as f32,
            ))
            .with_title("Taranaki");
        // 3. Parameters for building the OpenGL context.
        let cb = glium::glutin::ContextBuilder::new();
        // 4. Build the Display with the given window and OpenGL context parameters and register the
        //    window with the events_loop.
        let display = glium::Display::new(wb, cb, &events_loop).unwrap();

        let should_stop = Arc::new(AtomicBool::new(false));

        let render_film = film.clone();
        let render_config = config.clone();
        let ctrlhandler_should_stop = should_stop.clone();

        ctrlc::set_handler(move || {
            ctrlhandler_should_stop.store(true, AtomicOrdering::Relaxed);
        })
        .unwrap();

        let render_should_stop = should_stop.clone();

        let progress = Arc::new(AtomicUsize::new(0));
        let render_progress = progress.clone();

        // Compute total number of blocks
        let num_blocks_samples = (film.sampling_bounds.extent().fold(1, |acc, val| {
            acc * ((val as UInt + BLOCK_SIZE - 1) / BLOCK_SIZE)
        }) * scene.sampler.sample_count()) as usize;

        // Spawn the main rendering thread
        let mut render_job = Some(std::thread::spawn(move || {
            render(
                scene,
                render_film,
                render_config,
                render_should_stop,
                render_progress,
            );
        }));

        let (program, plane_vertex_buffer, plane_indices) = prepare_render_frame(&display);

        let mut rendered_texture = glium::texture::Texture2d::empty(
            &display,
            film.resolution.x as u32,
            film.resolution.y as u32,
        )
        .unwrap();

        let (tex_sender, tex_receiver) = mpsc::channel();

        let mut update_texture = true;

        events_loop.run(move |ev, _, control_flow| {
            // Clear buffers
            let mut frame = display.draw();
            frame.clear_color(0.0, 0.0, 0.0, 1.0);

            // Check if we need to update the texture again and if yes
            if update_texture {
                let film = film.clone();
                let tex_sender = tex_sender.clone();
                thread::spawn(move || {
                    copy_texture(film, tex_sender);
                });
                // We block any further updates of the texture until job completion
                update_texture = false;
            }

            // Check if we received the new texture yet and update if yes
            if let Ok(data) = tex_receiver.try_recv() {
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
                // Update the actual progress
                let processed = progress.load(AtomicOrdering::Relaxed);
                if processed < num_blocks_samples {
                    display.gl_window().window().set_title(
                        format!(
                            "Taranaki  {:.2}%",
                            100.0 * processed as f32 / num_blocks_samples as f32
                        )
                        .as_ref(),
                    )
                } else {
                    display.gl_window().window().set_title("Taranaki  ✔")
                }
            }

            // Get the window size to adjust rendered texture format
            let (win_width, win_height) = (
                display.gl_window().window().inner_size().width,
                display.gl_window().window().inner_size().height,
            );

            // Draw the texture
            frame
                .draw(
                    &plane_vertex_buffer,
                    &plane_indices,
                    &program,
                    &uniform! {
                        win_aspect_ratio: win_width as f32 / win_height as f32,
                        cam_aspect_ratio:  film.aspect_ratio as f32,
                        tex: rendered_texture.sampled(),
                    }, //&glium::uniforms::EmptyUniforms,
                    &Default::default(),
                )
                .unwrap();

            frame.finish().unwrap();

            // Wait a bit until polling for window events
            let next_frame_time = Instant::now() + std::time::Duration::from_nanos(5 * 16_666_667);
            *control_flow = glutin::event_loop::ControlFlow::WaitUntil(next_frame_time);
            match ev {
                glutin::event::Event::WindowEvent { event, .. } => match event {
                    glutin::event::WindowEvent::CloseRequested => {
                        // Stop the render and wait for result before exiting the program
                        should_stop.store(true, AtomicOrdering::Relaxed);
                    }
                    glutin::event::WindowEvent::KeyboardInput { input, .. } => {
                        match input.virtual_keycode {
                            Some(VirtualKeyCode::Escape) => {
                                // Stop the render and wait for result before exiting the program
                                should_stop.store(true, AtomicOrdering::Relaxed);
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                },
                _ => (),
            }
            if should_stop.load(AtomicOrdering::Relaxed) {
                render_job.take().map(thread::JoinHandle::join);
                *control_flow = glutin::event_loop::ControlFlow::Exit;
            }
        });
    }
}

fn copy_texture(film: Arc<Film>, tex_sender: Sender<Vec<f32>>) {
    let data = film
        .get_pixel_data()
        .iter()
        .flat_map(|p| {
            let pixel = match p.try_read() {
                Some(pix_mut) => (*pix_mut).clone(),
                _ => Pixel::default(),
            };
            vec![
                pixel.radiance_estimate.x as f32,
                pixel.radiance_estimate.y as f32,
                pixel.radiance_estimate.z as f32,
                pixel.filter_weights as f32,
            ]
        })
        .collect::<Vec<f32>>();

    if let Err(err) = tex_sender.send(data) {
        println!("Couldn't send the texture: {}", err);
    }
}

fn prepare_render_frame(
    display: &glium::Display,
) -> (Program, VertexBuffer<VertexGl>, IndexBuffer<u16>) {
    // TODO: make this relative path work on windows
    // The program that creates
    let program = glium::Program::from_source(
        display,
        include_str!("../shaders/preview.vert"),
        include_str!("../shaders/preview_xyz.frag"),
        // include_str!("../shaders/preview.frag"),
        None,
    )
    .unwrap();

    let plane_vertex_buffer = VertexBuffer::new(
        display,
        &[
            VertexGl {
                position: [1.0, 1.0], // top right
                uv: [0.0, 0.0],
            },
            VertexGl {
                position: [1.0, -1.0], // top left
                uv: [0.0, 1.0],
            },
            VertexGl {
                position: [-1.0, -1.0],
                uv: [1.0, 1.0], // bottom left
            },
            VertexGl {
                position: [-1.0, 1.0], // bottom right
                uv: [1.0, 0.0],
            },
        ],
    )
    .unwrap();

    let plane_indices = IndexBuffer::new(
        display,
        glium::index::PrimitiveType::TrianglesList,
        &[0, 1, 2, 2, 3, 0u16],
    )
    .unwrap();

    (program, plane_vertex_buffer, plane_indices)
}
