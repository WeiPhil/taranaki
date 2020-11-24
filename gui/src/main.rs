use std::{sync::mpsc, time::Instant};

use glium::{
    glutin::{self, event::VirtualKeyCode},
    implement_vertex, uniform, IndexBuffer, Program, Surface, VertexBuffer,
};
use log::{debug, info};
use taranaki_cli::cliparsing::parse_command_line;
use taranaki_core::utils::logger;
use taranaki_gui::guirenderer::render;

fn main() {
    let config = parse_command_line();

    logger::init();

    info!("Running in GUI mode");
    // 1. The **winit::EventsLoop** for handling events.
    let events_loop = glium::glutin::event_loop::EventLoop::new();
    // 2. Parameters for building the Window.
    let wb = glium::glutin::window::WindowBuilder::new()
        .with_inner_size(glium::glutin::dpi::LogicalSize::new(
            config.im_width as f32,
            config.im_height as f32,
        ))
        .with_title("Taranaki");
    // 3. Parameters for building the OpenGL context.
    let cb = glium::glutin::ContextBuilder::new();
    // 4. Build the Display with the given window and OpenGL context parameters and register the
    //    window with the events_loop.
    let display = glium::Display::new(wb, cb, &events_loop).unwrap();

    // Create a communication channel between the UI thread and the rendering thread
    let (render_tx, ui_rx) = mpsc::channel::<(u32, Vec<f32>)>();

    let config_render = config.clone();

    let render_time = Instant::now();

    // Spawn the main rendering thread
    std::thread::spawn(move || {
        render(config_render, render_tx);
    });

    let (program, plane_vertex_buffer, plane_indices) = prepare_render_frame(&display);

    let mut render_texture =
        glium::texture::Texture2d::empty(&display, config.im_width as u32, config.im_height as u32)
            .unwrap();

    events_loop.run(move |ev, _, control_flow| {
        // Clear buffers
        let mut frame = display.draw();
        frame.clear_color(0.0, 0.0, 0.0, 1.0);

        // Check if new data arrived
        let data_query = ui_rx.try_recv();

        // In case we queried data update the texture on the gpu
        match data_query {
            Ok((samples, image_data)) => {
                debug!("Received new data!");
                let image = glium::texture::RawImage2d::from_raw_rgb_reversed(
                    image_data.as_slice(),
                    (config.im_width as u32, config.im_height as u32),
                );

                render_texture = glium::texture::Texture2d::new(&display, image).unwrap();

                if samples < config.spp as u32 {
                    display.gl_window().window().set_title(
                        format!(
                            "Taranaki [Rendering progression {} of {}]",
                            samples, config.spp
                        )
                        .as_str(),
                    );
                } else {
                    let elapsed_time = render_time.elapsed().as_secs();
                    if elapsed_time > 60 {
                        display.gl_window().window().set_title(
                            format!(
                                "Taranaki [Done in {}m{}]",
                                elapsed_time / 60,
                                elapsed_time % 60
                            )
                            .as_str(),
                        );
                    } else {
                        display
                            .gl_window()
                            .window()
                            .set_title(format!("Taranaki [Done in {}s]", elapsed_time).as_str());
                    }
                }
            }
            _ => (),
        }

        let (win_width, win_height) = (
            display.gl_window().window().inner_size().width,
            display.gl_window().window().inner_size().height,
        );

        frame
            .draw(
                &plane_vertex_buffer,
                &plane_indices,
                &program,
                &uniform! {
                    win_aspect_ratio: win_width as f32 / win_height as f32,
                    cam_aspect_ratio: config.aspect_ratio as f32,
                    tex: &render_texture,
                }, //&glium::uniforms::EmptyUniforms,
                &Default::default(),
            )
            .unwrap();

        frame.finish().unwrap();

        // Wait a bit until polling for window events
        let next_frame_time = Instant::now() + std::time::Duration::from_nanos(16_666_667);
        *control_flow = glutin::event_loop::ControlFlow::WaitUntil(next_frame_time);
        match ev {
            glutin::event::Event::WindowEvent { event, .. } => match event {
                glutin::event::WindowEvent::CloseRequested => {
                    *control_flow = glutin::event_loop::ControlFlow::Exit;
                    return;
                }
                glutin::event::WindowEvent::KeyboardInput { input, .. } => {
                    match input.virtual_keycode {
                        Some(VirtualKeyCode::Escape) => {
                            *control_flow = glutin::event_loop::ControlFlow::Exit;
                            return;
                        }
                        _ => return,
                    }
                }
                _ => return,
            },
            _ => (),
        }
    });
}

#[derive(Copy, Clone)]
struct VertexGl {
    position: [f32; 2],
    tex_coords: [f32; 2],
}

implement_vertex!(VertexGl, position, tex_coords);

fn prepare_render_frame(
    display: &glium::Display,
) -> (Program, VertexBuffer<VertexGl>, IndexBuffer<u16>) {
    // Vertex shader used by the program (input are vertex positions which are then transformed and processed by the pipeline)
    let vertex_shader_src = std::fs::read_to_string("data/shader.vert").unwrap();

    // For every position and the interpolated pixels inbetween this outputs a color after some computations
    let fragment_shader_src = std::fs::read_to_string("data/shader.frag").unwrap();

    // The program that creates
    let program = glium::Program::from_source(
        display,
        vertex_shader_src.as_ref(),
        fragment_shader_src.as_ref(),
        None,
    )
    .unwrap();

    let plane_vertex_buffer = VertexBuffer::new(
        display,
        &[
            VertexGl {
                position: [-1.0, 1.0],
                tex_coords: [0.0, 1.0],
            },
            VertexGl {
                position: [-1.0, -1.0],
                tex_coords: [0.0, 0.0],
            },
            VertexGl {
                position: [1.0, -1.0],
                tex_coords: [1.0, 0.0],
            },
            VertexGl {
                position: [1.0, 1.0],
                tex_coords: [1.0, 1.0],
            },
        ],
    )
    .unwrap();

    let plane_indices = IndexBuffer::new(
        display,
        glium::index::PrimitiveType::TrianglesList,
        &[0, 1, 2, 0, 2, 3u16],
    )
    .unwrap();

    (program, plane_vertex_buffer, plane_indices)
}
