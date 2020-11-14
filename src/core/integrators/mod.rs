use crate::core::{ray::Ray, scene::Scene};
use crate::utils::{random::PCG32, vector::Color3f, UInt};
use std::{
    marker::{Send, Sync},
    sync::Arc,
};

pub mod normal;
pub mod raytracer;
pub mod raytracerlight;

pub trait SamplingIntegrator {
    fn sample(&self, ray: Ray, scene: &Scene, max_depth: UInt, rng: &mut PCG32) -> Color3f;
}
pub enum Integrator {
    SamplingIntegrator(Arc<dyn SamplingIntegrator + Sync + Send>),
}
