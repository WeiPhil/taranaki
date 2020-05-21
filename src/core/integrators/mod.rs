use crate::core::{hittable::HittableList, ray::Ray};
use crate::utils::{random::PCG32, vector::Color3f, UInt};
use std::{
    marker::{Send, Sync},
    sync::Arc,
};

pub mod raytracer;

pub trait SamplingIntegrator {
    fn sample(&self, ray: Ray, world: &HittableList, max_depth: UInt, rng: &mut PCG32) -> Color3f;
}
pub enum Integrator {
    SamplingIntegrator(Arc<dyn SamplingIntegrator + Sync + Send>),
}
