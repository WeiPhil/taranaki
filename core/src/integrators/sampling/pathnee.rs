use crate::{
    base::{
        ray::Ray,
        records::{BsdfLobe, BsdfRecord, DirectLightRecord, Measure, PositionRecord},
        spectrum::{SpectralPdfAccumulator, Spectrum, Zero},
        Int,
    },
    bsdfs::BsdfInterface,
    emitters::EmitterInterface,
    film::aov::AovData,
    gen_struct_config,
    integrators::SamplingIntegratorInterface,
    samplers::{Sampler, SamplerInterface},
    scene::Scene,
    shapes::ShapeInterface,
};

#[derive(Debug, Clone)]
pub struct PathNeeIntegrator {
    /// Maximum number of bounces before terminating a path (-1 = infinity)
    max_depth: Int,
    /// Russian roulette starting depth (-1 = never use russian roulette)
    rr_start_depth: Int,
    /// Should we account for direct hits on environment maps or not ?
    envmap_visible: bool,
}

gen_struct_config!(PathNeeIntegratorConfig for PathNeeIntegrator, {
    max_depth: Int = -1,
    rr_start_depth: Int = 5,
    envmap_visible: bool = true,
});

impl From<PathNeeIntegratorConfig> for PathNeeIntegrator {
    fn from(config: PathNeeIntegratorConfig) -> PathNeeIntegrator {
        PathNeeIntegrator {
            max_depth: config.max_depth,
            rr_start_depth: config.rr_start_depth,
            envmap_visible: config.envmap_visible,
        }
    }
}

impl SamplingIntegratorInterface for PathNeeIntegrator {
    fn sample(
        &self,
        ray: &mut Ray,
        scene: &Scene,
        sampler: &mut Sampler,
    ) -> (Spectrum, Option<Vec<AovData>>) {
        let mut throughput = Spectrum::from(1.0);

        // The product of the wavelenght_dependent probabilities along a path
        // This is simply 1 for rgb renderers
        let mut spectral_pdf = SpectralPdfAccumulator::new();
        // Total incident radiance at the camera
        let mut incident_rad = Spectrum::zero();
        let mut depth = 1;

        // First intersection with the scene stored in an option
        let mut next_its = scene.ray_intersect(ray);
        let mut its;
        // If we directly hit an emitter should we account for the emitted radiance?
        let mut query_emitted_radiance = true;
        // We keep track of the relative index of refraction of the path
        let mut eta = 1.0;

        loop {
            // If no intersection was found we might still hit an environment map
            if next_its.is_none() {
                if (self.envmap_visible || depth != 1) && query_emitted_radiance {
                    if let Some((emitter_value, _)) = scene.lighthierarchy.eval_environment(ray) {
                        incident_rad += spectral_pdf.mis_weight() * throughput * emitter_value;
                    }
                }
                break;
            }
            // We can safely unwrap the intersection
            its = next_its.unwrap();

            /*
             * Special case that should theoretically not be handled by next-event estimation.
             * We add the contributiont of the intersected emitter if queried
             */
            if query_emitted_radiance {
                // if we hit an emissive shape, add it's contribution
                if let Some(emitter) = its.shape.emitter(scene) {
                    let emit_pos_rec = PositionRecord::from_its(&its);
                    incident_rad += spectral_pdf.mis_weight()
                        * throughput
                        * emitter.eval_position(&emit_pos_rec, ray);
                }
            }

            // Any contribution of depth less or equal to max_depth has been accounted for, return
            if depth >= self.max_depth && self.max_depth >= 0 {
                break;
            }

            /**** Emitter Sampling ****/

            // Ignore emitter sampling for BSDFs that have no smooth lobes
            if !(its.bsdf.lobes(&its) & BsdfLobe::SMOOTH).is_empty() {
                // Create a new direct sampling record
                let mut direct_light_rec = DirectLightRecord::from(&its);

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
                        // The spectral weight does not include the current bsdf, we have to include it for
                        // an unbiased estimate of the direct light except for emitters with Dirac measures where
                        // the spectral pdf is unchanged.
                        let spectral_weight = if direct_light_rec.measure == Measure::Dirac {
                            spectral_pdf.mis_weight()
                        } else {
                            (spectral_pdf * its.bsdf.pdf(&bsdf_rec)).mis_weight()
                        };

                        // add the light contribution to the final estimate
                        incident_rad += spectral_weight * throughput * emitted_rad * bsdf_eval;
                    }
                }
            }

            /**** BSDF Sampling for next direction ****/

            // Sample a new direction from the bsdf and update the throughput accordingly */
            let mut bsdf_rec = BsdfRecord::from_its(&its);
            let (bsdf_value, bsdf_pdf) = its.bsdf.sample_and_pdf(&mut bsdf_rec, sampler);

            if bsdf_value.is_zero() {
                break;
            }
            // Update the spectral pdfs' product (relevant for spectral only)
            spectral_pdf *= bsdf_pdf;

            throughput *= bsdf_value;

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
            next_its = scene.ray_intersect(ray);

            // Only query the emitted radiance on emitter for Dirac BSDFs to avoid double counting contributions in the recursive call
            query_emitted_radiance = !(bsdf_rec.sampled_lobe & (BsdfLobe::DIRAC)).is_empty();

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

        (incident_rad, None)
    }
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;
    use crate::{
        base::configparsing::{
            ui::{update_on_drag_or_lost_focus, ConfigurableUi, UpdateWith},
            TnkiConfigId,
        },
        scene::SceneEdit,
    };
    use std::collections::HashMap;

    impl UpdateWith<PathNeeIntegratorConfig> for PathNeeIntegrator {}

    impl ConfigurableUi for PathNeeIntegratorConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::Context,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label("max depth");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.max_depth)
                                .clamp_range(-1..=Int::MAX)
                                .speed(1),
                        ),
                        &mut update_parent,
                    );
                });

                ui.horizontal(|ui| {
                    ui.label("russian roulette start depth");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.rr_start_depth)
                                .clamp_range(-1..=Int::MAX)
                                .speed(1),
                        ),
                        &mut update_parent,
                    );
                });

                if ui
                    .checkbox(&mut self.envmap_visible, "Envmap visibility")
                    .clicked()
                {
                    update_parent = true;
                }
            });
            update_parent
        }
    }
}
