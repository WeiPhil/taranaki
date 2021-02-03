pub mod ao;
pub mod normal;
pub mod path;
pub mod pathbsdf;
pub mod pathnee;
pub mod simple;

use crate::{base::ray::Ray, gen_enum_config, scene::Scene};
use crate::{base::vector::Color3f, samplers::Sampler};

use self::ao::*;
use self::normal::*;
use self::path::*;
use self::pathbsdf::*;
use self::pathnee::*;
use self::simple::*;

pub enum Integrator {
    Sampling(SamplingIntegrator),
}

gen_enum_config!(IntegratorConfig for Integrator, {
    Sampling as "sampling" : SamplingIntegratorConfig,
});

#[enum_dispatch(SamplingIntegratorPlugin)]
pub enum SamplingIntegrator {
    Normal(NormalIntegrator),
    Simple(SimpleIntegrator),
    AmbientOcclusion(AmbientOcclusionIntegrator),
    Path(PathIntegrator),
    PathBsdf(PathBsdfIntegrator),
    PathNee(PathNeeIntegrator),
}

gen_enum_config!(SamplingIntegratorConfig for SamplingIntegrator, {
    Normal as "normal" : NormalIntegratorConfig,
    Simple as "simple" : SimpleIntegratorConfig,
    AmbientOcclusion as "ao" : AmbientOcclusionIntegratorConfig,
    Path as "path" : PathIntegratorConfig,
    PathBsdf as "path_bsdf" : PathBsdfIntegratorConfig,
    PathNee as "path_nee" : PathNeeIntegratorConfig,
});

#[enum_dispatch]
pub trait SamplingIntegratorPlugin {
    fn sample(&self, ray: Ray, scene: &Scene, sampler: &mut Sampler) -> Color3f;
}
