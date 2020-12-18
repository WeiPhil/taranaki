pub mod ao;
pub mod normal;
pub mod pathbsdf;
pub mod simple;

use crate::{gen_enum_config, ray::Ray, scene::Scene};
use crate::{samplers::Sampler, utils::vector::Color3f};

use self::ao::*;
use self::normal::*;
use self::pathbsdf::*;
use self::simple::*;

pub enum Integrator {
    Sampling(SamplingIntegrator),
}

gen_enum_config!(IntegratorConfig for Integrator, {
    Sampling as "sampling" : SamplingIntegratorConfig,
});

pub enum SamplingIntegrator {
    PathBsdf(PathBsdfIntegrator),
    Normal(NormalIntegrator),
    Simple(SimpleIntegrator),
    AmbientOcclusion(AmbientOcclusionIntegrator),
}

gen_enum_config!(SamplingIntegratorConfig for SamplingIntegrator, {
    PathBsdf as "path_bsdf" : PathBsdfIntegratorConfig,
    Normal as "normal" : NormalIntegratorConfig,
    Simple as "simple" : SimpleIntegratorConfig,
    AmbientOcclusion as "ao" : AmbientOcclusionIntegratorConfig,
});

impl From<SamplingIntegratorConfig> for Integrator {
    fn from(sampling_integrator: SamplingIntegratorConfig) -> Self {
        match sampling_integrator {
            SamplingIntegratorConfig::PathBsdf(integrator_config) => {
                IntegratorConfig::Sampling(SamplingIntegratorConfig::PathBsdf(integrator_config))
                    .into()
            }
            SamplingIntegratorConfig::Normal(integrator_config) => {
                IntegratorConfig::Sampling(SamplingIntegratorConfig::Normal(integrator_config))
                    .into()
            }
            SamplingIntegratorConfig::Simple(integrator_config) => {
                IntegratorConfig::Sampling(SamplingIntegratorConfig::Simple(integrator_config))
                    .into()
            }
            SamplingIntegratorConfig::AmbientOcclusion(integrator_config) => {
                IntegratorConfig::Sampling(SamplingIntegratorConfig::AmbientOcclusion(
                    integrator_config,
                ))
                .into()
            }
        }
    }
}

pub trait SamplingIntegratorPlugin {
    fn sample(&self, ray: Ray, scene: &Scene, sampler: &mut Sampler) -> Color3f;
}

impl SamplingIntegratorPlugin for SamplingIntegrator {
    fn sample(&self, ray: Ray, scene: &Scene, sampler: &mut Sampler) -> Color3f {
        match self {
            SamplingIntegrator::PathBsdf(integrator) => integrator.sample(ray, scene, sampler),
            SamplingIntegrator::Normal(integrator) => integrator.sample(ray, scene, sampler),
            SamplingIntegrator::Simple(integrator) => integrator.sample(ray, scene, sampler),
            SamplingIntegrator::AmbientOcclusion(integrator) => {
                integrator.sample(ray, scene, sampler)
            }
        }
    }
}
