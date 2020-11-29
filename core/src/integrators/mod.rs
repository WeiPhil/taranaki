use crate::{ray::Ray, scene::Scene};
use crate::{
    samplers::Sampler,
    utils::{vector::Color3f, UInt},
};

use self::normal::NormalIntegrator;
use self::raytracer::Raytracer;
use self::raytracerlight::RaytracerLight;

pub mod normal;
pub mod raytracer;
pub mod raytracerlight;

pub enum Integrator {
    Sampling(SamplingIntegrator),
}

pub enum SamplingIntegrator {
    RaytracerLight(RaytracerLight), // TODO : remove
    Raytracer(Raytracer),           // TODO : remove
    Normal(NormalIntegrator),
}

pub trait SamplingIntegratorPlugin {
    fn sample(&self, ray: Ray, scene: &Scene, max_depth: UInt, sampler: &mut Sampler) -> Color3f;
}

impl SamplingIntegratorPlugin for SamplingIntegrator {
    fn sample(&self, ray: Ray, scene: &Scene, max_depth: UInt, sampler: &mut Sampler) -> Color3f {
        match self {
            SamplingIntegrator::RaytracerLight(integrator) => {
                integrator.sample(ray, scene, max_depth, sampler)
            }
            SamplingIntegrator::Raytracer(integrator) => {
                integrator.sample(ray, scene, max_depth, sampler)
            }
            SamplingIntegrator::Normal(integrator) => {
                integrator.sample(ray, scene, max_depth, sampler)
            }
        }
    }
}
