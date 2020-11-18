use super::SamplingIntegratorPlugin;
use crate::core::{ray::Ray, scene::Scene};
use crate::utils::{random::PCG32, vector::*, Float, UInt};

pub struct NormalIntegrator;

impl NormalIntegrator {
    pub fn new() -> NormalIntegrator {
        NormalIntegrator
    }
}

impl Default for NormalIntegrator {
    fn default() -> Self {
        Self::new()
    }
}

impl SamplingIntegratorPlugin for NormalIntegrator {
    fn sample(&self, ray: Ray, scene: &Scene, _max_depth: UInt, _rng: &mut PCG32) -> Color3f {
        if let Some(rec) = scene.ray_intersect(&ray, 0.001, Float::MAX) {
            rec.sh_frame.n.abs()
        } else {
            Color3f::zeros()
        }
    }
}
