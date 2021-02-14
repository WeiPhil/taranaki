use crate::{
    base::ray::Ray,
    base::records::{BsdfRecord, PositionRecord},
    base::{vector::*, Int},
    bsdfs::BsdfPlugin,
    emitters::EmitterPlugin,
    gen_struct_config,
    integrators::SamplingIntegratorPlugin,
    samplers::{Sampler, SamplerPlugin},
    scene::Scene,
    shapes::ShapePlugin,
};

pub struct PathBsdfIntegrator {
    /// Maximum number of bounces before terminating a path
    max_depth: Int,
    /// Russian roulette starting depth (-1 = never use russian roulette)
    rr_start_depth: Int,
}

gen_struct_config!(PathBsdfIntegratorConfig for PathBsdfIntegrator, {
    max_depth: Int where "default_max_depth" = -1,
    rr_start_depth: Int where "default_rr_start_depth" = 5,
});

impl PathBsdfIntegrator {
    pub fn new(config: PathBsdfIntegratorConfig) -> PathBsdfIntegrator {
        PathBsdfIntegrator {
            max_depth: config.max_depth,
            rr_start_depth: config.rr_start_depth,
        }
    }
}

impl SamplingIntegratorPlugin for PathBsdfIntegrator {
    fn sample(&self, mut ray: Ray, scene: &Scene, sampler: &mut Sampler) -> Color3f {
        let mut throughput = Vector3f::new(1.0, 1.0, 1.0);
        let mut depth = 1;
        let mut incident_rad = Vector3f::zeros();
        // We keep track of the relative index of refraction of the path
        let mut eta = 1.0;

        loop {
            if let Some(its) = scene.ray_intersect(&ray) {
                if let Some(emitter) = its.shape.emitter() {
                    // we hit a light, add it's contribution and return
                    let emit_pos_rec = PositionRecord::from_its(&its);
                    incident_rad +=
                        throughput.component_mul(&emitter.eval(&emit_pos_rec, &ray.dir));
                    return incident_rad;
                }

                if depth >= self.max_depth && self.max_depth >= 0 {
                    break;
                }
                let mut bsdf_rec = BsdfRecord::from_its(&its);
                let bsdf_value = its.bsdf.sample(&mut bsdf_rec, sampler.next_2d());
                // if an outgoing direction was successfully sampled
                if bsdf_value == Color3f::new(1.0, 0.0, 0.0) {
                    return bsdf_value;
                }
                if let Some(wo) = bsdf_rec.wo {
                    ray.update_with(its.pos, its.sh_frame.to_world(&wo), true);
                }
                throughput.component_mul_assign(&bsdf_value);
                // keep track of the relative index of refraction
                eta *= bsdf_rec.eta;

                /*
                 *  Use russian roulette to avoid long path that don't contribute significantly to the estimate.
                 *  While russian roulette increases variance, the gain in speed compensates the variance introduced greatly.
                 */
                if depth >= self.rr_start_depth && self.rr_start_depth >= 0 {
                    let q = (throughput.max() * eta * eta).min(0.95);
                    if sampler.next() >= q {
                        break;
                    }
                    throughput /= q;
                }
                depth += 1;
            } else if let Some((emitter_value, _)) = scene.lighthierarchy.eval_environment(&ray.dir)
            {
                // If no intersection was found we might still hit an environment map
                incident_rad += throughput.component_mul(&emitter_value);
                return incident_rad;
            } else {
                return incident_rad;
            }
        }

        incident_rad
    }
}
