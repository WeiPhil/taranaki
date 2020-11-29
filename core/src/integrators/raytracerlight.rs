use super::SamplingIntegratorPlugin;
use crate::{
    bsdfs::{BsdfPlugin, BsdfRecord},
    emitters::EmitterPlugin,
    ray::Ray,
    samplers::SamplerPlugin,
    scene::Scene,
};
use crate::{
    samplers::Sampler,
    utils::{vector::*, Float, UInt},
};

pub struct RaytracerLight {}

impl RaytracerLight {
    pub fn new() -> RaytracerLight {
        RaytracerLight {}
    }
}

impl Default for RaytracerLight {
    fn default() -> Self {
        Self::new()
    }
}

impl SamplingIntegratorPlugin for RaytracerLight {
    fn sample(
        &self,
        mut ray: Ray,
        scene: &Scene,
        max_depth: UInt,
        sampler: &mut Sampler,
    ) -> Color3f {
        let mut throughput = Vector3f::new(1.0, 1.0, 1.0);
        let mut bounces = 0;
        let mut result = Vector3f::zeros();

        while let Some(its) = scene.ray_intersect(&ray, 0.001, Float::MAX) {
            if let Some(emitter) = its.emitter {
                // we hit a light, add it's contribution and return
                throughput.component_mul_assign(&emitter.eval(&its));
                result += throughput;
                return result;
            }

            if bounces < max_depth {
                let mut bsdf_rec = BsdfRecord::from(&its);

                // eval * cos(theta)
                let bsdf_value = its.bsdf.sample(&mut bsdf_rec, sampler.next_2d());
                ray.update_with(its.p, its.sh_frame.to_world(&bsdf_rec.wo));

                throughput.component_mul_assign(&bsdf_value);
                bounces += 1;
                continue;
            }
            return result;
        }

        result
    }
}
