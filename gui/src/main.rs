use crossbeam_channel::tick;
use futures::executor::ThreadPool;
use taranaki_cli::cliparsing::parse_command_line;
use taranaki_core::base::logger::{self, info};

use taranaki_gui::{
    tnkieventhandler::{TnkiEvent, TnkiEventHandler},
    tnkigui::TnkiGui,
};

use std::rc::Rc;

use egui_glow::glow::HasContext;

fn main() {
    let render_job = parse_command_line(false);

    logger::init();

    info!("Running in GUI mode");

    // Create the main winit event loop and build a window
    let event_loop = glutin::event_loop::EventLoop::with_user_event();

    let initial_render_jobs = if let Some(render_job) = render_job {
        vec![render_job]
    } else {
        Vec::new()
    };

    // Async Executor setup
    let executor = ThreadPool::new().unwrap();
    let event_loop_proxy = event_loop.create_proxy();

    // Setting up egui
    let (gl_window, gl) = create_display(&event_loop);
    let gl = Rc::new(gl);

    let mut egui = egui_glow::EguiGlow::new(&gl_window.window(), gl.clone());

    let mut new_style = (*egui.egui_ctx.style()).clone();
    new_style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    egui.egui_ctx.set_style(new_style);

    let mut gui = TnkiGui::new(
        initial_render_jobs,
        gl.clone(),
        event_loop_proxy.clone(),
        executor,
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
            *control_flow = if gui.update_and_run(&mut egui, gl_window.window()) {
                gl_window.window().request_redraw();
                glutin::event_loop::ControlFlow::Poll
            } else {
                glutin::event_loop::ControlFlow::Wait
            };

            {
                unsafe {
                    gl.clear_color(0.1, 0.1, 0.1, 1.0);
                    gl.clear(egui_glow::glow::COLOR_BUFFER_BIT);
                }
                // Everything here is drawn before egui
                egui.paint(gl_window.window());
                // Everything here is drawn on top of egui
                gl_window.swap_buffers().unwrap();
            }
        };

        match event {
            // Platform-dependent event handlers to workaround a winit bug
            // See: https://github.com/rust-windowing/winit/issues/987
            // See: https://github.com/rust-windowing/winit/issues/1619
            glutin::event::Event::RedrawEventsCleared if cfg!(windows) => update_and_draw_gui(),
            glutin::event::Event::RedrawRequested(_) if !cfg!(windows) => update_and_draw_gui(),
            glutin::event::Event::UserEvent(tnki_event) => {
                TnkiEventHandler::handle_gui_event(tnki_event, &gl_window, &mut gui, control_flow);
            }
            glutin::event::Event::WindowEvent { event, .. } => {
                use glutin::event::WindowEvent;
                if matches!(event, WindowEvent::CloseRequested | WindowEvent::Destroyed) {
                    *control_flow = glutin::event_loop::ControlFlow::Exit;
                }

                if let glutin::event::WindowEvent::Resized(physical_size) = &event {
                    gl_window.resize(*physical_size);
                } else if let glutin::event::WindowEvent::ScaleFactorChanged {
                    new_inner_size,
                    ..
                } = &event
                {
                    gl_window.resize(**new_inner_size);
                }

                egui.on_event(&event);

                gl_window.window().request_redraw(); // TODO: ask egui if the events warrants a repaint instead

                if let glutin::event::WindowEvent::CloseRequested = event {
                    TnkiEventHandler::handle_gui_event(
                        TnkiEvent::Exit,
                        &gl_window,
                        &mut gui,
                        control_flow,
                    )
                }
            }
            glutin::event::Event::LoopDestroyed => {
                egui.destroy();
            }

            _ => (),
        }
    });
}

fn create_display(
    event_loop: &glutin::event_loop::EventLoop<TnkiEvent>,
) -> (
    glutin::WindowedContext<glutin::PossiblyCurrent>,
    egui_glow::glow::Context,
) {
    let icon = image::load_from_memory(include_bytes!("../tnki_icon.png")).unwrap();
    let window_builder = glutin::window::WindowBuilder::new()
        .with_resizable(true)
        .with_inner_size(glutin::dpi::LogicalSize::new(1280, 760))
        .with_title(if cfg!(feature = "rgb") {
            "Taranaki (Rgb)"
        } else {
            "Taranaki (Spectral)"
        })
        .with_window_icon(
            glutin::window::Icon::from_rgba(icon.into_rgba8().into_raw(), 128, 128).ok(),
        );

    let gl_window = unsafe {
        glutin::ContextBuilder::new()
            .with_depth_buffer(0)
            .with_srgb(true)
            .with_stencil_buffer(0)
            .with_vsync(true)
            .build_windowed(window_builder, event_loop)
            .unwrap()
            .make_current()
            .unwrap()
    };

    let gl = unsafe {
        egui_glow::glow::Context::from_loader_function(|s| gl_window.get_proc_address(s))
    };

    (gl_window, gl)
}
