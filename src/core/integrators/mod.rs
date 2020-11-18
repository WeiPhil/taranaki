use crate::core::{ray::Ray, scene::Scene};
use crate::utils::{random::PCG32, vector::Color3f, UInt};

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
    fn sample(&self, ray: Ray, scene: &Scene, max_depth: UInt, rng: &mut PCG32) -> Color3f;
}

impl SamplingIntegratorPlugin for SamplingIntegrator {
    fn sample(&self, ray: Ray, scene: &Scene, max_depth: UInt, rng: &mut PCG32) -> Color3f {
        match self {
            SamplingIntegrator::RaytracerLight(integrator) => {
                integrator.sample(ray, scene, max_depth, rng)
            }
            SamplingIntegrator::Raytracer(integrator) => {
                integrator.sample(ray, scene, max_depth, rng)
            }
            SamplingIntegrator::Normal(integrator) => integrator.sample(ray, scene, max_depth, rng),
        }
    }
}
