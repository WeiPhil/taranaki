pub mod renderframe;
pub mod tnkieventhandler;
pub mod tnkigui;
pub mod tools;
pub mod window_context;

use std::sync::Arc;

use egui_glow::egui_winit::winit;
use futures::executor::ThreadPool;
use taranaki_cli::cliparsing::parse_command_line;
use taranaki_core::base::logger::{self, info};

use crate::{
    tnkieventhandler::{TnkiEvent, TnkiEventHandler},
    tnkigui::TnkiGui,
    window_context::GlutinWindowContext,
};

pub fn run() {
    let render_job = parse_command_line(false);

    logger::init();

    info!("Running in GUI mode");

    // Create the main winit event loop and build a window
    let event_loop = winit::event_loop::EventLoopBuilder::<TnkiEvent>::with_user_event()
        .build()
        .unwrap();

    let initial_render_jobs = if let Some(render_job) = render_job {
        vec![render_job]
    } else {
        Vec::new()
    };

    // Async Executor setup
    let executor = ThreadPool::new().unwrap();
    let event_loop_proxy = egui::mutex::Mutex::new(event_loop.create_proxy());

    // Setting up egui
    let (gl_window, gl) = create_display(&event_loop);
    let gl = Arc::new(gl);

    let mut egui = egui_glow::EguiGlow::new(&event_loop, gl.clone(), None, None);

    let mut new_style = (*egui.egui_ctx.style()).clone();
    new_style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    egui.egui_ctx.set_style(new_style);

    let mut gui = TnkiGui::new(
        initial_render_jobs,
        gl.clone(),
        event_loop_proxy.clone(),
        executor,
    );

    let ctrlc_event_loop_proxy = event_loop.create_proxy();
    ctrlc::set_handler(move || {
        ctrlc_event_loop_proxy.send_event(TnkiEvent::Exit).ok();
    })
    .unwrap();

    egui.egui_ctx.set_request_repaint_callback(move |info| {
        event_loop_proxy
            .lock()
            .send_event(TnkiEvent::WakeUp(info.delay))
            .expect("Cannot send event");
    });

    // Approximately a 60FPS refresh rate is forced
    let mut repaint_delay = std::time::Duration::from_millis(16);

    let _ = event_loop.run(move |event, event_loop_window_target| {
        let mut update_and_draw_gui = || {
            gui.update_and_run(&mut egui, gl_window.window());

            event_loop_window_target.set_control_flow(if repaint_delay.is_zero() {
                gl_window.window().request_redraw();
                winit::event_loop::ControlFlow::Poll
            } else if let Some(repaint_after_instant) =
                std::time::Instant::now().checked_add(repaint_delay)
            {
                winit::event_loop::ControlFlow::WaitUntil(repaint_after_instant)
            } else {
                winit::event_loop::ControlFlow::Wait
            });

            {
                unsafe {
                    use egui_glow::glow::HasContext as _;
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
            winit::event::Event::WindowEvent { event, .. } => {
                use winit::event::WindowEvent;
                if matches!(event, WindowEvent::CloseRequested | WindowEvent::Destroyed) {
                    event_loop_window_target.exit();
                    return;
                }

                if matches!(event, WindowEvent::RedrawRequested) {
                    update_and_draw_gui();
                    return;
                }

                if let winit::event::WindowEvent::Resized(physical_size) = &event {
                    gl_window.resize(*physical_size);
                }

                let event_response = egui.on_window_event(gl_window.window(), &event);

                if event_response.repaint {
                    gl_window.window().request_redraw();
                }
            }
            winit::event::Event::UserEvent(event) => TnkiEventHandler::handle_gui_event(
                event,
                event_loop_window_target,
                &mut repaint_delay,
                &mut gui,
            ),
            winit::event::Event::LoopExiting => {
                egui.destroy();
            }
            winit::event::Event::NewEvents(winit::event::StartCause::ResumeTimeReached {
                ..
            }) => {
                gl_window.window().request_redraw();
            }

            _ => (),
        }
    });
}

fn create_display(
    event_loop: &winit::event_loop::EventLoopWindowTarget<TnkiEvent>,
) -> (GlutinWindowContext, egui_glow::glow::Context) {
    let glutin_window_context = unsafe { GlutinWindowContext::new(event_loop) };
    let gl = unsafe {
        egui_glow::glow::Context::from_loader_function(|s| {
            let s = std::ffi::CString::new(s)
                .expect("failed to construct C string from string for gl proc address");

            glutin_window_context.get_proc_address(&s)
        })
    };

    (glutin_window_context, gl)
}
