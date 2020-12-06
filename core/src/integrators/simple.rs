use super::SamplingIntegratorPlugin;
use crate::{
    bsdfs::{BsdfPlugin, BsdfRecord},
    emitters::{EmitterDirectRecord, EmitterPlugin},
    ray::Ray,
    samplers::SamplerPlugin,
    scene::Scene,
};
use crate::{
    samplers::Sampler,
    shapes::ShapePlugin,
    utils::{vector::*, Float, UInt},
};

pub struct SimpleIntegrator {}

impl SimpleIntegrator {
    pub fn new() -> SimpleIntegrator {
        SimpleIntegrator {}
    }
}

impl Default for SimpleIntegrator {
    fn default() -> Self {
        Self::new()
    }
}

impl SamplingIntegratorPlugin for SimpleIntegrator {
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
            if let Some(emitter) = its.shape.emitter() {
                // we hit a light, add it's contribution and return
                let mut emitter_rec =
                    EmitterDirectRecord::from(&its, crate::emitters::EmitterMeasure::Area);
                throughput.component_mul_assign(&emitter.eval_direct(&emitter_rec));
                result += throughput;
                return result;
            }

            if bounces < max_depth {
                let mut bsdf_rec = BsdfRecord::from(&its);

                // eval * cos(theta)
                let bsdf_value = its.bsdf.sample(&mut bsdf_rec, sampler.next_2d());
                ray.update_with(its.pos, its.sh_frame.to_world(&bsdf_rec.wo.unwrap()));

                throughput.component_mul_assign(&bsdf_value);
                bounces += 1;
                continue;
            }
            return result;
        }

        result
    }
}
