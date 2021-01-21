use crate::{
    bsdfs::{BsdfPlugin, BsdfRecord},
    emitters::EmitterPlugin,
    gen_struct_config,
    integrators::SamplingIntegratorPlugin,
    ray::Ray,
    records::{EmitterDirectRecord, PositionRecord, SamplingMeasure},
    samplers::{Sampler, SamplerPlugin},
    scene::Scene,
    shapes::ShapePlugin,
    utils::{vector::*, UInt},
};

pub struct PathBsdfIntegrator {
    /// Maximum number of bounces before terminating a path
    max_depth: UInt,
}

gen_struct_config!(PathBsdfIntegratorConfig for PathBsdfIntegrator, {
    max_depth: UInt where "default_max_depth" = 5,
});

impl PathBsdfIntegrator {
    pub fn new(config: PathBsdfIntegratorConfig) -> PathBsdfIntegrator {
        PathBsdfIntegrator {
            max_depth: config.max_depth,
        }
    }
}

impl Default for PathBsdfIntegrator {
    fn default() -> Self {
        Self::new(PathBsdfIntegratorConfig::default())
    }
}

impl SamplingIntegratorPlugin for PathBsdfIntegrator {
    fn sample(&self, mut ray: Ray, scene: &Scene, sampler: &mut Sampler) -> Color3f {
        let mut throughput = Vector3f::new(1.0, 1.0, 1.0);
        let mut bounces = 0;
        let mut result = Vector3f::zeros();

        while let Some(its) = scene.ray_intersect(&ray) {
            if let Some(emitter) = its.shape.emitter() {
                // we hit a light, add it's contribution and return
                let emitter_rec = EmitterDirectRecord::from(ray.origin)
                    .with_emit_pos_rec(PositionRecord::from_its(&its));

                throughput.component_mul_assign(&emitter.eval_direct(&emitter_rec));
                result += throughput;
                return result;
            }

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
