pub mod ao;
pub mod normal;
pub mod pathbsdf;
pub mod pathnee;
pub mod simple;

use crate::{gen_enum_config, ray::Ray, scene::Scene};
use crate::{samplers::Sampler, utils::vector::Color3f};

use self::ao::*;
use self::normal::*;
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
    PathBsdf(PathBsdfIntegrator),
    PathNee(PathNeeIntegrator),
    Normal(NormalIntegrator),
    Simple(SimpleIntegrator),
    AmbientOcclusion(AmbientOcclusionIntegrator),
}

gen_enum_config!(SamplingIntegratorConfig for SamplingIntegrator, {
    PathBsdf as "path_bsdf" : PathBsdfIntegratorConfig,
    PathNee as "path_nee" : PathNeeIntegratorConfig,
    Normal as "normal" : NormalIntegratorConfig,
    Simple as "simple" : SimpleIntegratorConfig,
    AmbientOcclusion as "ao" : AmbientOcclusionIntegratorConfig,
});

#[enum_dispatch]
pub trait SamplingIntegratorPlugin {
    fn sample(&self, ray: Ray, scene: &Scene, sampler: &mut Sampler) -> Color3f;
}
