use crate::{
    base::ray::Ray,
    base::records::{BsdfLobe, BsdfRecord, DirectLightRecord, PositionRecord, SamplingMeasure},
    base::{vector::*, Float, Int},
    bsdfs::BsdfPlugin,
    emitters::EmitterPlugin,
    gen_struct_config,
    integrators::SamplingIntegratorPlugin,
    samplers::Sampler,
    samplers::SamplerPlugin,
    scene::Scene,
    shapes::ShapePlugin,
};
use num_traits::Zero;

pub struct PathIntegrator {
    /// Maximum number of bounces before terminating a path (-1 = infinity)
    max_depth: Int,
    /// Russian roulette starting depth (-1 = never use russian roulette)
    rr_start_depth: Int,
}

gen_struct_config!(PathIntegratorConfig for PathIntegrator, {
    max_depth: Int where "default_max_depth" = -1,
    rr_start_depth: Int where "default_rr_start_depth" = 5,
});

impl PathIntegrator {
    pub fn new(config: PathIntegratorConfig) -> PathIntegrator {
        PathIntegrator {
            max_depth: config.max_depth,
            rr_start_depth: config.rr_start_depth,
        }
    }
}

#[allow(dead_code)]
enum MisWeighting {
    PowerHeuristic,
    BalanceHeuristic,
}

const MIS_WEIGHTING: MisWeighting = MisWeighting::PowerHeuristic;

/**
 *  Returns the power/balance heurisitic MIS weight. The first argument is the
 *  pdf of the sampled technique while the second argument is the pdf
 *  with which the other technique would hypothetically sampled that event
*/
fn mis_weight(pdf_sampled: Float, pdf_other: Float) -> Float {
    match MIS_WEIGHTING {
        MisWeighting::BalanceHeuristic => pdf_sampled / (pdf_sampled + pdf_other),
        MisWeighting::PowerHeuristic => {
            let pdf_sampled_sqr = pdf_sampled * pdf_sampled;
            let pdf_other_sqr = pdf_other * pdf_other;
            pdf_sampled_sqr / (pdf_sampled_sqr + pdf_other_sqr)
        }
    }
}

impl SamplingIntegratorPlugin for PathIntegrator {
    fn sample(&self, mut ray: Ray, scene: &Scene, sampler: &mut Sampler) -> Color3f {
        let mut throughput = Vector3f::new(1.0, 1.0, 1.0);

        // Total incident radiance at the camera
        let mut incident_rad = Vector3f::zeros();
        let mut depth = 1;

        // First intersection with the scene stored in an option
        let mut its_opt = scene.ray_intersect(&ray);
        let mut its;
        // If we directly hit an emitter should we account for the emitted radiance?
        let mut query_emitted_radiance = true;
        // We keep track of the relative index of refraction of the path
        let mut eta = 1.0;

        loop {
            // If no intersection was found we might still hit an environment map
            if its_opt.is_none() {
                if query_emitted_radiance {
                    if let Some((emitter_value, _)) =
                        scene.lighthierarchy.eval_environment(&ray.dir)
                    {
                        incident_rad += throughput.component_mul(&emitter_value);
                    }
                }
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

            // Any contribution of depth less or equal to max_depth has been accounted for, return
            if depth >= self.max_depth && self.max_depth >= 0 {
                break;
            }

            // Prepare a direct lighting record for direct light sampling and evaluation
            let mut direct_light_rec = DirectLightRecord::from(&its);

            /**** Emitter Sampling ****/

            // Ignore emitter sampling for non-smooth BSDFs
            if !(its.bsdf.lobes() & BsdfLobe::SMOOTH).is_empty() {
                // Create a new direct sampling record

                // Sample a light
                let emitted_rad =
                    scene
                        .lighthierarchy
                        .sample_direct(scene, &mut direct_light_rec, true, sampler);

                if !emitted_rad.is_zero() {
                    // set the outgoing direction to point to the emitter
                    let bsdf_rec = BsdfRecord::from_its(&its)
                        .with_wo(its.sh_frame.to_local(&direct_light_rec.dir.unwrap()));

                    // The eval function takes into account the cosine factor for the geometric term
                    // (the other cosine term is handled in the light hierarchy)
                    let bsdf_eval = its.bsdf.eval(&bsdf_rec);

                    if !bsdf_eval.is_zero() {
                        // Compute the probability of hypothetically sampling this direction with bsdf sampling
                        let bsdf_pdf = its.bsdf.pdf(&bsdf_rec);

                        // Get the probability that this direction was sampled
                        let emitter_pdf = direct_light_rec.pdf;

                        // add the MIS weightted light contribution to the final estimate
                        incident_rad += mis_weight(emitter_pdf, bsdf_pdf)
                            * throughput.component_mul(&emitted_rad.component_mul(&bsdf_eval));
                    }
                }
            }

            /**** BSDF Sampling ****/

            // Sample a new direction from the bsdf and update the throughput accordingly */
            let mut bsdf_rec = BsdfRecord::from_its(&its);
            let bsdf_value = its.bsdf.sample(&mut bsdf_rec, sampler.next_2d());

            if bsdf_value.is_zero() {
                break;
            }

            // Update the throughput of the ray
            throughput.component_mul_assign(&bsdf_value);

            // keep track of the relative index of refraction
            eta *= bsdf_rec.eta;

            // if an outgoing direction was successfully sampled update the ray
            // else, break out of the loop and return the current estimate
            if let Some(wo) = bsdf_rec.wo {
                ray.update_with(its.pos, its.sh_frame.to_world(&wo), true);
            } else {
                break;
            }

            // Get the next possible intersection
            its_opt = scene.ray_intersect(&ray);

            let mut emitter_value = Color3f::zeros();
            // Fill the direct light record and the value associated to it
            if let Some(emit_its) = its_opt.as_ref() {
                if let Some(emitter) = emit_its.shape.emitter() {
                    // Fill in the direct light record to later get the pdf from the light hierarchy
                    direct_light_rec = direct_light_rec
                        .fill_with_emit_its(&emit_its)
                        .with_measure(SamplingMeasure::SolidAngle);

                    emitter_value =
                        emitter.eval(&direct_light_rec.emit_pos_rec.as_ref().unwrap(), &ray.dir);
                }
            } else {
                // If no intersection was found we might still hit an environment map
                if let Some((value, env_emitter)) = scene.lighthierarchy.eval_environment(&ray.dir)
                {
                    emitter_value = value;

                    // Fill in the direct light record to later get the pdf from the light hierarchy
                    direct_light_rec = direct_light_rec
                        .fill_with_env_emitter(env_emitter, &ray.dir)
                        .with_measure(SamplingMeasure::SolidAngle);
                }
            }

            // Only query the emitted radiance on emitter for Dirac BSDFs to avoid double counting in te recursive call
            query_emitted_radiance = !(bsdf_rec.sampled_lobe & (BsdfLobe::DIRAC)).is_empty();

            // Add an MIS weighted contribution if there is any contribution
            if !emitter_value.is_zero() {
                // Get the probability of sampling that direction using bsdf sampling
                let bsdf_pdf = its.bsdf.pdf(&bsdf_rec);

                // In the rare case where we sampled a dirac bsdf (e.g. the bsdf contained both smooth lobes and a dirac)
                // the probability of sampling the dirac lobe using light sampling is 0
                let emitter_pdf = if !(bsdf_rec.sampled_lobe & (BsdfLobe::DIRAC)).is_empty() {
                    query_emitted_radiance = false;
                    0.0
                } else {
                    scene.lighthierarchy.pdf_direct(&direct_light_rec)
                };
                let mis_weight = mis_weight(bsdf_pdf, emitter_pdf);
                incident_rad += mis_weight * throughput.component_mul(&emitter_value);
            }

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
        }

        incident_rad
    }
}
