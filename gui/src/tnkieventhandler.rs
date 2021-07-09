use glium::glutin::event_loop::ControlFlow;
use taranaki_core::renderjob::RenderJob;

use crate::gui::Gui;

/// Different types of events that are used to handle asyncronous jobs in the ui
#[derive(Debug)]
pub enum TnkiEvent {
    /// A new texture update for the renderframe
    TextureUpdate(Vec<f32>),
    /// Adds a new render job to the gui
    AddRenderJob(Box<RenderJob>),
    /// Pass true if we should write the bitmap to the disk
    RenderJobEnd(bool),
    /// Wakes up and updates the gui (if any change)
    WakeUp,
    /// Stops any ongoing job and exits the gui
    Exit,
}

pub struct TnkiEventHandler;

impl TnkiEventHandler {
    pub fn handle_gui_event(tnki_event: TnkiEvent, gui: &mut Gui, control_flow: &mut ControlFlow) {
        match tnki_event {
            TnkiEvent::AddRenderJob(render_job) => {
                if !gui.active_render_job_running() {
                    gui.add_render_job_as_active(*render_job);
                } else {
                    gui.add_render_job(*render_job);
                }
            }
            TnkiEvent::TextureUpdate(render_texture_data) => {
                gui.update_render_frame_texture(render_texture_data);
            }
            TnkiEvent::RenderJobEnd(write_bitmap) => gui.render_job_end(write_bitmap),
            TnkiEvent::Exit => {
                if let Some(active_render_job) = gui.active_render_job() {
                    active_render_job.job.set_should_stop(true);
                }
                *control_flow = ControlFlow::Exit;
            }
            TnkiEvent::WakeUp => gui.display().gl_window().window().request_redraw(),
        }
    }
}
