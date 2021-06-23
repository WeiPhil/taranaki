use futures::executor::ThreadPool;
use std::{
    sync::Arc,
    sync::{atomic::AtomicBool, atomic::Ordering},
};
use taranaki_cli::cliparsing::parse_command_line;
use taranaki_core::{
    base::logger::{self, info},
    renderer::TnkiEvent,
};

use taranaki_gui::{gui::Gui, tnkieventhandler::TnkiEventHandler};

use glium::{glutin, glutin::event::Event};

fn main() {
    let render_job = parse_command_line(false);

    logger::init();

    info!("Running in GUI mode");

    // Create the main winit event loop and build a window
    let event_loop = glium::glutin::event_loop::EventLoop::<TnkiEvent>::with_user_event();
    let wb = glium::glutin::window::WindowBuilder::new()
        .with_inner_size(glium::glutin::dpi::LogicalSize::new(1280, 760))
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
        ctrlhandler_should_stop.store(true, Ordering::Relaxed);
    })
    .unwrap();

    let initial_render_jobs = if let Some(render_job) = render_job {
        vec![render_job]
    } else {
        Vec::new()
    };

    let mut gui = Gui::new(initial_render_jobs, &display);

    // Setting up egui
    let mut egui = egui_glium::EguiGlium::new(&display);
    let mut new_style = (*egui.ctx().style()).clone();
    new_style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    egui.ctx().set_style(new_style);

    // Async Executor setup
    let executor = ThreadPool::new().unwrap();
    let event_loop_proxy = event_loop.create_proxy();
    let tnki_event_handler =
        TnkiEventHandler::new(event_loop_proxy.clone(), render_should_stop.clone());

    // Uncomment for FPS count
    // let mut time = Instant::now();
    // let mut frame_count = 0;

    event_loop.run(move |event, _, control_flow| {
        // Uncomment for FPS count
        // frame_count = frame_count + 1;
        // if time.elapsed().as_secs_f32() >= 1.0 {
        //     println!("FPS : {}", frame_count);
        //     time = Instant::now();
        //     frame_count = 0;
        // }

        let event_loop_proxy = event_loop_proxy.clone();

        let update_and_draw_gui = || {
            if gui.update(&display, &mut egui, event_loop_proxy, &executor) {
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
            Event::RedrawEventsCleared if cfg!(windows) => update_and_draw_gui(),
            Event::RedrawRequested(_) if !cfg!(windows) => update_and_draw_gui(),

            Event::WindowEvent { event, .. } => {
                egui.on_event(event, control_flow);
                display.gl_window().window().request_redraw(); // TODO: ask egui if the events warrants a repaint instead
            }
            Event::UserEvent(tnki_event) => tnki_event_handler.handle_gui_event(
                tnki_event,
                &executor,
                &mut gui,
                &display,
                control_flow,
            ),

            _ => (),
        }
    });
}
