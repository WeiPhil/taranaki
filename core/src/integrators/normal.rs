use super::SamplingIntegratorPlugin;
use crate::{ray::Ray, scene::Scene};
use crate::{
    samplers::Sampler,
    utils::{vector::*, UInt},
};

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
    fn sample(&self, ray: Ray, scene: &Scene, _max_depth: UInt, _sampler: &mut Sampler) -> Color3f {
        if let Some(rec) = scene.ray_intersect(&ray) {
            rec.sh_frame.n.abs()
        } else {
            Color3f::zeros()
        }
    }
}
