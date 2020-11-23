use glium::glutin::{self, event::VirtualKeyCode};
use log::info;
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

    events_loop.run(move |ev, _, control_flow| {
        render(config.clone(), &display);

        let next_frame_time =
            std::time::Instant::now() + std::time::Duration::from_nanos(16_666_667);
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
