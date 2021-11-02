pub mod pssmlt;

use crate::{
    base::{
        configparsing::{Configurable, TnkiConfigId},
        pmf::Pmf,
        random::Pcg32,
        ray::Ray,
        spectrum::Spectrum,
        vector::{Point2f, Vector2f},
        Float,
    },
    film::FilmBlock,
    gen_enum_config,
    renderer::{ProgressData, RenderError, RenderSuccess},
    renderjob::RenderJob,
    samplers::{MetropolisSamplerConfig, Sampler, SamplerInterface},
    scene::Scene,
    sensors::SensorInterface,
};

pub use self::pssmlt::*;

use crossbeam_channel::Sender;
use rayon::iter::{IntoParallelIterator, ParallelIterator};

#[enum_dispatch(MltIntegratorInterface)]
#[derive(Debug, Clone)]
pub enum MltIntegrator {
    Pssmlt(PssmltIntegrator),
}

gen_enum_config!(MltIntegratorConfig for MltIntegrator, {
    Pssmlt as "pssmlt" : PssmltIntegratorConfig,
});

#[enum_dispatch]
pub trait MltIntegratorInterface {
    fn sample(&self, ray: &mut Ray, scene: &Scene, sampler: &mut Sampler) -> Spectrum;
    fn render(
        &self,
        render_job: &RenderJob,
        progress_sender: Option<&Sender<ProgressData>>,
    ) -> Result<RenderSuccess, RenderError>;
}

impl MltIntegrator {
    pub fn render(
        &self,
        render_job: &RenderJob,
        progress_sender: Option<&Sender<ProgressData>>,
    ) -> Result<RenderSuccess, RenderError> {
        match &self {
            MltIntegrator::Pssmlt(integrator) => integrator.render(render_job, progress_sender),
        }
    }
}

impl Configurable for MltIntegratorConfig {
    fn id(&self) -> TnkiConfigId {
        match &self {
            MltIntegratorConfig::Pssmlt(config) => config.id(),
        }
    }
}
