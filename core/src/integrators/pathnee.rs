use crate::{
    bsdfs::{BsdfPlugin, BsdfRecord},
    emitters::EmitterPlugin,
    gen_struct_config,
    integrators::SamplingIntegratorPlugin,
    ray::Ray,
    records::{EmitterDirectRecord, SamplingMeasure},
    samplers::{Sampler, SamplerPlugin},
    scene::Scene,
    shapes::ShapePlugin,
    utils::{vector::*, UInt},
};

pub struct PathNeeIntegrator {
    /// Maximum number of bounces before terminating a path
    max_depth: UInt,
}

gen_struct_config!(PathNeeIntegratorConfig for PathNeeIntegrator, {
    max_depth: UInt where "default_max_depth" = 5,
});

impl PathNeeIntegrator {
    pub fn new(config: PathNeeIntegratorConfig) -> PathNeeIntegrator {
        PathNeeIntegrator {
            max_depth: config.max_depth,
        }
    }
}

impl Default for PathNeeIntegrator {
    fn default() -> Self {
        Self::new(PathNeeIntegratorConfig::default())
    }
}

impl SamplingIntegratorPlugin for PathNeeIntegrator {
    fn sample(&self, mut ray: Ray, scene: &Scene, sampler: &mut Sampler) -> Color3f {
        let mut throughput = Vector3f::new(1.0, 1.0, 1.0);
        let mut bounces = 0;
        let mut result = Vector3f::zeros();

        while let Some(its) = scene.ray_intersect(&ray) {
            // if let Some(emitter) = its.shape.emitter() {
            //     // we hit a light, add it's contribution and return
            //     let emitter_rec = EmitterDirectRecord::from(&its, SamplingMeasure::Area);
            //     throughput.component_mul_assign(&emitter.eval_direct(&emitter_rec));
            //     result += throughput;
            //     return result;
            // }

            if bounces < self.max_depth {
                let mut bsdf_rec = BsdfRecord::from(&its);

                let bsdf_value = its.bsdf.sample(&mut bsdf_rec, sampler.next_2d());
                // if an outgoing direction was successfully sampled
                if let Some(wo) = bsdf_rec.wo {
                    ray.update_with(its.pos, its.sh_frame.to_world(&wo), true);
                }
                throughput.component_mul_assign(&bsdf_value);
                bounces += 1;
                continue;
            }
            return result;
        }

        result
    }
}
