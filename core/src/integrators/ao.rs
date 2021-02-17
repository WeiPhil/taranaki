use super::SamplingIntegratorPlugin;
use crate::{base::ray::Ray, base::warp, samplers::SamplerPlugin, scene::Scene};
use crate::{base::vector::*, samplers::Sampler};
use crate::{base::INF, gen_struct_config};

#[derive(Debug)]
pub struct AmbientOcclusionIntegrator;

gen_struct_config!(AmbientOcclusionIntegratorConfig for AmbientOcclusionIntegrator);

impl AmbientOcclusionIntegrator {
    pub fn new() -> AmbientOcclusionIntegrator {
        AmbientOcclusionIntegrator {}
    }
}

impl Default for AmbientOcclusionIntegrator {
    fn default() -> Self {
        Self::new()
    }
}

impl SamplingIntegratorPlugin for AmbientOcclusionIntegrator {
    fn sample(&self, ray: Ray, scene: &Scene, sampler: &mut Sampler) -> Color3f {
        if let Some(its) = scene.ray_intersect(&ray) {
            let shadow_ray = Ray::new_shadow(
                its.pos,
                its.sh_frame
                    .to_world(&warp::square_to_cosine_hemisphere(sampler.next_2d())),
                INF,
            );
            if !scene.shadow_ray_intersect(&shadow_ray) {
                return Color3f::new(1.0, 1.0, 1.0);
            }
        }
        Color3f::zeros()
    }
}
