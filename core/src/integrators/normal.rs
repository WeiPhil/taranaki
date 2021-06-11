use super::SamplingIntegratorPlugin;
use crate::{base::ray::Ray, gen_struct_config, scene::Scene};
use crate::{
    base::spectrum::{Spectrum, Zero},
    samplers::Sampler,
};

#[derive(Debug, Clone)]
pub struct NormalIntegrator;

gen_struct_config!(NormalIntegratorConfig for NormalIntegrator);

impl NormalIntegrator {
    pub fn new(_config : NormalIntegratorConfig) -> NormalIntegrator {
        NormalIntegrator
    }
}

impl SamplingIntegratorPlugin for NormalIntegrator {
    fn sample(&self, ray: &mut Ray, scene: &Scene, _sampler: &mut Sampler) -> Spectrum {
        if let Some(rec) = scene.ray_intersect(&ray) {
            Spectrum::from_slice(rec.sh_frame.n.abs().as_slice())
        } else {
            Spectrum::zero()
        }
    }
}
