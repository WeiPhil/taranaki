use super::SamplingIntegratorInterface;
use crate::samplers::Sampler;
use crate::{
    base::ray::{Ray, ShadowRay},
    base::{
        spectrum::{Spectrum, Zero},
        warp,
    },
    samplers::SamplerInterface,
    scene::Scene,
};
use crate::{base::INF, gen_struct_config};

#[derive(Debug, Clone)]
pub struct PssmltIntegrator;

gen_struct_config!(PssmltIntegratorConfig for PssmltIntegrator);

impl PssmltIntegrator {
    pub fn new(_config: PssmltIntegratorConfig) -> PssmltIntegrator {
        PssmltIntegrator
    }
}

impl SamplingIntegratorInterface for PssmltIntegrator {
    fn sample(&self, ray: &mut Ray, scene: &Scene, sampler: &mut Sampler) -> Spectrum {
        if let Some(its) = scene.ray_intersect(ray) {
            let shadow_ray = ShadowRay::new(
                its.pos,
                its.sh_frame
                    .to_world(&warp::square_to_cosine_hemisphere(sampler.next_2d())),
                INF,
            );
            if !scene.shadow_ray_intersect(&shadow_ray) {
                return Spectrum::repeat(1.0);
            }
        }
        Spectrum::zero()
    }
}
