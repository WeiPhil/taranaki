use super::SamplingIntegratorInterface;
use crate::{base::ray::Ray, gen_struct_config, scene::Scene};
use crate::{
    base::spectrum::{Spectrum, Zero},
    samplers::Sampler,
};

#[derive(Debug, Clone)]
pub struct NormalsIntegrator;

gen_struct_config!(NormalsIntegratorConfig for NormalsIntegrator);

impl NormalsIntegrator {
    pub fn new(_config: NormalsIntegratorConfig) -> NormalsIntegrator {
        NormalsIntegrator
    }
}

impl SamplingIntegratorInterface for NormalsIntegrator {
    fn sample(&self, ray: &mut Ray, scene: &Scene, _sampler: &mut Sampler) -> Spectrum {
        if let Some(rec) = scene.ray_intersect(ray) {
            Spectrum::from_slice(rec.sh_frame.n.abs().as_slice())
        } else {
            Spectrum::zero()
        }
    }
}
