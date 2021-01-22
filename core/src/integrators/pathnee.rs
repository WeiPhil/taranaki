use crate::{
    bsdfs::{BsdfPlugin, BsdfRecord},
    emitters::EmitterPlugin,
    gen_struct_config,
    integrators::SamplingIntegratorPlugin,
    ray::Ray,
    records::{EmitterDirectRecord, PositionRecord},
    samplers::Sampler,
    scene::Scene,
    shapes::ShapePlugin,
    utils::{vector::*, UInt},
};

pub struct PathNeeIntegrator {
    /// Maximum number of bounces before terminating a path
    _max_depth: UInt,
}

gen_struct_config!(PathNeeIntegratorConfig for PathNeeIntegrator, {
    max_depth: UInt where "default_max_depth" = 5,
});

impl PathNeeIntegrator {
    pub fn new(config: PathNeeIntegratorConfig) -> PathNeeIntegrator {
        PathNeeIntegrator {
            _max_depth: config.max_depth,
        }
    }
}

impl Default for PathNeeIntegrator {
    fn default() -> Self {
        Self::new(PathNeeIntegratorConfig::default())
    }
}

impl SamplingIntegratorPlugin for PathNeeIntegrator {
    fn sample(&self, ray: Ray, scene: &Scene, sampler: &mut Sampler) -> Color3f {
        let mut throughput = Vector3f::new(1.0, 1.0, 1.0);

        let mut result = Vector3f::zeros();

        if let Some(its) = scene.ray_intersect(&ray) {
            /* 1. Special case, we hit a light with the first ray */

            // if we hit a light, add it's contribution and return
            if let Some(emitter) = its.shape.emitter() {
                let emitter_rec = EmitterDirectRecord::from(ray.origin, None)
                    .with_emit_pos_rec(PositionRecord::from_its(&its));

                throughput.component_mul_assign(&emitter.eval_direct(&emitter_rec));
                result += throughput;
                return result;
            }

            /* 2. On any other surface, sample an emitter and add its contribution  */

            // Create a new direct sampling record
            let mut emit_direct_rec = EmitterDirectRecord::from(its.pos, Some(its.sh_frame.n));

            let value =
                scene
                    .lighthierarchy
                    .sample_direct(scene, &mut emit_direct_rec, true, sampler);

            let mut bsdf_rec = BsdfRecord::from(&its);
            // set the outgoing direction to point to the emitter
            let local_light_dir: Vector3f = its.sh_frame.to_local(&-emit_direct_rec.dir.unwrap());
            bsdf_rec.wo = Some(local_light_dir);

            // The eval function takes into account the cosine factor for the geometric term
            // (the other cosine term is handled in the light hierarchy)
            let bsdf_value = its.bsdf.eval(&bsdf_rec);

            throughput.component_mul_assign(&value.component_mul(&bsdf_value));
            result += throughput;
        }

        result
    }
}
