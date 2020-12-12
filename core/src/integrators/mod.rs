use crate::{ray::Ray, scene::Scene};
use crate::{samplers::Sampler, utils::vector::Color3f};

use self::ao::AmbientOcclusionIntegrator;
use self::normal::NormalIntegrator;
use self::pathbsdf::PathBsdfIntegrator;
use self::simple::SimpleIntegrator;

pub mod ao;
pub mod normal;
pub mod pathbsdf;
pub mod simple;

pub enum Integrator {
    Sampling(SamplingIntegrator),
}

pub enum SamplingIntegrator {
    PathBsdf(PathBsdfIntegrator),
    Normal(NormalIntegrator),
    Simple(SimpleIntegrator),
    AmbientOcclusion(AmbientOcclusionIntegrator),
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
