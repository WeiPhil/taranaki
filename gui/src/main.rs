use futures::executor::ThreadPool;
use taranaki_cli::cliparsing::parse_command_line;
use taranaki_core::base::logger::{self, info};

use crossbeam_channel::tick;

use taranaki_gui::{
    tnkieventhandler::{TnkiEvent, TnkiEventHandler},
    tnkigui::TnkiGui,
};

use glium::{
    glutin,
    glutin::{event::Event, window::Icon},
};

fn main() {
    let render_job = parse_command_line(false);

    logger::init();

    info!("Running in GUI mode");

    // Create the main winit event loop and build a window
    let event_loop = glium::glutin::event_loop::EventLoop::<TnkiEvent>::with_user_event();

    let icon = image::load_from_memory(include_bytes!("../tnki_icon.png")).unwrap();
    let wb = glium::glutin::window::WindowBuilder::new()
        .with_inner_size(glium::glutin::dpi::LogicalSize::new(1280, 760))
        .with_title(if cfg!(feature = "rgb") {
            "Taranaki (Rgb)"
        } else {
            "Taranaki (Spectral)"
        })
        .with_window_icon(Icon::from_rgba(icon.into_rgba8().into_raw(), 128, 128).ok());
    // Create the opengl context
    let cb = glium::glutin::ContextBuilder::new()
        .with_depth_buffer(0)
        .with_srgb(true)
        .with_stencil_buffer(0)
        .with_vsync(true);
    // Build the Display with the given window and OpenGL context parameters and register the
    // window with the events_loop.
    let display = glium::Display::new(wb, cb, &event_loop).unwrap();

    let initial_render_jobs = if let Some(render_job) = render_job {
        vec![render_job]
    } else {
        Vec::new()
    };

    // Async Executor setup
    let executor = ThreadPool::new().unwrap();
    let event_loop_proxy = event_loop.create_proxy();

    // Setting up egui
    let mut egui = egui_glium::EguiGlium::new(&display);
    let mut new_style = (*egui.egui_ctx.style()).clone();
    new_style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    egui.egui_ctx.set_style(new_style);

    let mut gui = TnkiGui::new(
        initial_render_jobs,
        &display,
        event_loop_proxy.clone(),
        executor.clone(),
    );

    let ctrlc_event_loop_proxy = event_loop_proxy.clone();
    ctrlc::set_handler(move || {
        ctrlc_event_loop_proxy.send_event(TnkiEvent::Exit).ok();
    })
    .unwrap();

    // We continuously wakeup the gui to check for any potential progress updates
    let tick = tick(std::time::Duration::from_millis(34));
    std::thread::spawn(move || loop {
        tick.recv().unwrap();
        event_loop_proxy.send_event(TnkiEvent::WakeUp).ok();
    });

    event_loop.run(move |event, _, control_flow| {
        let mut update_and_draw_gui = || {
            *control_flow = if gui.update(&mut egui, &display) {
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
                egui.on_event(&event);
                display.gl_window().window().request_redraw(); // TODO: ask egui if the events warrants a repaint instead
                if let glutin::event::WindowEvent::CloseRequested = event {
                    TnkiEventHandler::handle_gui_event(
                        TnkiEvent::Exit,
                        &display,
                        &mut gui,
                        control_flow,
                    )
                }
            }
            Event::UserEvent(tnki_event) => {
                TnkiEventHandler::handle_gui_event(tnki_event, &display, &mut gui, control_flow);
            }

            _ => (),
        }
    });
}
