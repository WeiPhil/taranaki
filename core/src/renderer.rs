use std::sync::Arc;

use crate::base::bbox::Bbox2i;
use crate::{integrators::Integrator, renderjob::RenderJob};

use crossbeam_channel::Sender;

use std::thread::ThreadId;

pub struct Renderer {
    /// The render job to execute.
    /// We use an Arc to allow convenient read-only access from other threads
    pub render_job: Arc<RenderJob>,
    /// A simple progress sender (number of blocks completeded * samples count per block)
    // An optional event sender when the gui is used with the renderer
    progress_sender: Option<Sender<ProgressData>>,
}

/// The result of a successfull render
pub struct RenderSuccess;
/// The result of an incomplete render
pub enum RenderError {
    Interrupted,
}

pub enum ProgressData {
    StartBlock((Bbox2i, ThreadId)),
    EndBlock((usize, ThreadId)),
}

/// Entry point for any render with an optional argument in case the render is always diplayed in the gui
pub fn render(
    render_job: Arc<RenderJob>,
    progress_sender: Option<Sender<ProgressData>>,
) -> Result<RenderSuccess, RenderError> {
    let renderer = Renderer {
        render_job,
        progress_sender,
    };
    renderer.render()
}

impl Renderer {
    pub fn render(&self) -> Result<RenderSuccess, RenderError> {
        match &self.render_job.scene().integrator {
            Integrator::Sampling(integrator) => {
                integrator.render(&self.render_job, self.progress_sender.as_ref())
            }
            Integrator::Mlt(integrator) => {
                integrator.render(&self.render_job, self.progress_sender.as_ref())
            }
        }
    }
}
