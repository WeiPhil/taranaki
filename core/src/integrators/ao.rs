use super::SamplingIntegratorPlugin;
use crate::{
    bsdfs::{BsdfPlugin, BsdfRecord},
    ray::Ray,
    samplers::SamplerPlugin,
    scene::Scene,
};
use crate::{gen_struct_config, utils::INF};
use crate::{samplers::Sampler, utils::vector::*};

pub struct AmbientOcclusionIntegrator {}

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
        let mut throughput = Vector3f::new(1.0, 1.0, 1.0);

        let mut result = Vector3f::zeros();

        if let Some(its) = scene.ray_intersect(&ray) {
            let mut bsdf_rec = BsdfRecord::from(&its);

            let bsdf_value = its.bsdf.sample(&mut bsdf_rec, sampler.next_2d());
            // if an outgoing direction was successfully sampled
            if let Some(wo) = bsdf_rec.wo {
                let shadow_ray = Ray::new_shadow(its.pos, its.sh_frame.to_world(&wo), INF);
                if scene.shadow_ray_intersect(&shadow_ray) {
                    return Color3f::zeros();
                }
            }
            throughput.component_mul_assign(&bsdf_value);
            result += throughput;
        }

        result
    }
}
