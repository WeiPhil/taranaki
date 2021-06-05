pub mod ao;
pub mod normal;
pub mod path;
pub mod pathbsdf;
pub mod pathnee;

use crate::{
    base::{ray::Ray, spectrum::Spectrum},
    gen_enum_config,
    samplers::Sampler,
    scene::Scene,
};

use self::ao::*;
use self::normal::*;
use self::path::*;
use self::pathbsdf::*;
use self::pathnee::*;

#[derive(Debug, Clone)]
pub enum Integrator {
    Sampling(SamplingIntegrator),
}

gen_enum_config!(IntegratorConfig for Integrator, {
    Sampling as "sampling" : SamplingIntegratorConfig,
});

#[enum_dispatch(SamplingIntegratorPlugin)]
#[derive(Debug, Clone)]
pub enum SamplingIntegrator {
    Normal(NormalIntegrator),
    AmbientOcclusion(AmbientOcclusionIntegrator),
    Path(PathIntegrator),
    PathBsdf(PathBsdfIntegrator),
    PathNee(PathNeeIntegrator),
}

gen_enum_config!(SamplingIntegratorConfig for SamplingIntegrator, {
    Normal as "normal" : NormalIntegratorConfig,
    AmbientOcclusion as "ao" : AmbientOcclusionIntegratorConfig,
    Path as "path" : PathIntegratorConfig,
    PathBsdf as "pathbsdf" : PathBsdfIntegratorConfig,
    PathNee as "pathnee" : PathNeeIntegratorConfig,
});

#[enum_dispatch]
pub trait SamplingIntegratorPlugin {
    fn sample(&self, ray: &mut Ray, scene: &Scene, sampler: &mut Sampler) -> Spectrum;
}
