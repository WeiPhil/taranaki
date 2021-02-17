use super::SamplingIntegratorPlugin;
use crate::{base::ray::Ray, gen_struct_config, scene::Scene};
use crate::{base::vector::*, samplers::Sampler};

#[derive(Debug)]
pub struct NormalIntegrator;

gen_struct_config!(NormalIntegratorConfig for NormalIntegrator);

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
    fn sample(&self, ray: Ray, scene: &Scene, _sampler: &mut Sampler) -> Color3f {
        if let Some(rec) = scene.ray_intersect(&ray) {
            rec.sh_frame.n.abs()
        } else {
            Color3f::zeros()
        }
    }
}
