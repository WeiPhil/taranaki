use crate::{
    bsdfs::{BsdfPlugin, BsdfRecord},
    emitters::EmitterPlugin,
    gen_struct_config,
    integrators::SamplingIntegratorPlugin,
    ray::Ray,
    records::{EmitterDirectRecord, PositionRecord},
    samplers::Sampler,
    samplers::SamplerPlugin,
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

        // Total incident radiance at the camera
        let mut incident_rad = Vector3f::zeros();
        let mut depth = 1;

        // First intersection with the scene
        let mut its_opt = scene.ray_intersect(&ray);
        let mut its;
        let mut query_emitted_radiance = true;

        while depth <= self.max_depth {
            // If no intersection was found break out of the loop
            if its_opt.is_none() {
                break;
            }
            // We can safely unwrap the intersection
            its = its_opt.unwrap();

            /*
             * Special case that should theoretically not be handled by next-event estimation.
             * We add the contributiont of the intersected emitter if queried
             */
            if query_emitted_radiance {
                // if we hit an emissive shape, add it's contribution
                if let Some(emitter) = its.shape.emitter() {
                    let emit_pos_rec = PositionRecord::from_its(&its);
                    incident_rad +=
                        throughput.component_mul(&emitter.eval(&emit_pos_rec, &ray.dir));
                }
            }

            // Any contribution of depth less or equal to max_depth has been accounted for
            if depth >= self.max_depth {
                break;
            }

            /**** Emitter Sampling ****/

            // Create a new direct sampling record
            let mut emit_direct_rec = EmitterDirectRecord::from(its.pos, Some(its.sh_frame.n));

            let emitted_rad =
                scene
                    .lighthierarchy
                    .sample_direct(scene, &mut emit_direct_rec, true, sampler);

            // set the outgoing direction to point to the emitter
            let bsdf_rec = BsdfRecord::from_its(&its)
                .with_wo(its.sh_frame.to_local(&-emit_direct_rec.dir.unwrap()));

            // The eval function takes into account the cosine factor for the geometric term
            // (the other cosine term is handled in the light hierarchy)
            let bsdf_eval = its.bsdf.eval(&bsdf_rec);

            // Todo: add is_zero function from zero trait
            if bsdf_eval != Color3f::zeros() {
                // add the light contribution to the final estimate
                incident_rad += throughput.component_mul(&emitted_rad.component_mul(&bsdf_eval));
            }

            /**** BSDF Sampling for next direction ****/

            // Sample a new direction from the bsdf and update the throughput accordingly */
            let mut bsdf_rec = BsdfRecord::from_its(&its);
            let bsdf_value = its.bsdf.sample(&mut bsdf_rec, sampler.next_2d());
            throughput.component_mul_assign(&bsdf_value);

            // if an outgoing direction was successfully sampled update the ray
            // else, break out of the loop and return the current estimate
            if let Some(wo) = bsdf_rec.wo {
                ray.update_with(its.pos, its.sh_frame.to_world(&wo), true);
            } else {
                break;
            }

            // Get the next possible intersection
            its_opt = scene.ray_intersect(&ray);
            // Avoid double counting the energy of a possible emitter intersected by the recursive call
            query_emitted_radiance = false;
            depth += 1;
        }

        incident_rad
    }
}
