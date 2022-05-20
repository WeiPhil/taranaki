use crate::{
    base::{
        ray::Ray,
        records::{BsdfLobe, BsdfRecord, DirectLightRecord, Measure, PhaseRecord, PositionRecord},
        spectrum::{SpectralPdf, SpectralPdfAccumulator, Spectrum, Zero},
        Float, Int, ScalarFloat,
    },
    bsdfs::BsdfInterface,
    emitters::EmitterInterface,
    film::{aov::AovData, AovDescription},
    gen_struct_config,
    integrators::SamplingIntegratorInterface,
    mediums::{Medium, MediumConfig, MediumInterface, SampledDistance},
    phases::PhaseFunctionInterface,
    samplers::{Sampler, SamplerInterface},
    scene::Scene,
    shapes::{ShapeInterface, ShapeRef},
};

#[derive(Debug, Clone)]
pub struct PathVolIntegrator {
    /// Maximum number of bounces before terminating a path (-1 = infinity)
    max_depth: Int,
    /// Russian roulette starting depth (-1 = never use russian roulette)
    rr_start_depth: Int,
    /// Should we account for direct hits on environment maps or not ?
    envmap_visible: bool,
    /// The medium in which the scene is rendered. None indicates vacuum.
    scene_medium: Option<Medium>,
}

gen_struct_config!(PathVolIntegratorConfig for PathVolIntegrator, {
    max_depth: Int = -1,
    rr_start_depth: Int = 5,
    envmap_visible: bool = true,
    scene_medium : Option<MediumConfig> = None,
});

impl From<PathVolIntegratorConfig> for PathVolIntegrator {
    fn from(config: PathVolIntegratorConfig) -> PathVolIntegrator {
        PathVolIntegrator {
            max_depth: config.max_depth,
            rr_start_depth: config.rr_start_depth,
            scene_medium: config.scene_medium.map(|medium| medium.into()),
            envmap_visible: config.envmap_visible,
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
fn mis_weight(pdf_sampled: SpectralPdf, pdf_other: SpectralPdf) -> Float {
    #[cfg(feature = "spectral")]
    {
        let pdf_sampled = pdf_sampled[0];
        let pdf_other = pdf_other[0];
        match MIS_WEIGHTING {
            MisWeighting::BalanceHeuristic => pdf_sampled / (pdf_sampled + pdf_other),
            MisWeighting::PowerHeuristic => {
                let pdf_sampled_sqr = pdf_sampled * pdf_sampled;
                let pdf_other_sqr = pdf_other * pdf_other;
                pdf_sampled_sqr / (pdf_sampled_sqr + pdf_other_sqr)
            }
        }
    }
    #[cfg(feature = "rgb")]
    {
        match MIS_WEIGHTING {
            MisWeighting::BalanceHeuristic => pdf_sampled / (pdf_sampled + pdf_other),
            MisWeighting::PowerHeuristic => {
                let pdf_sampled_sqr = pdf_sampled * pdf_sampled;
                let pdf_other_sqr = pdf_other * pdf_other;
                pdf_sampled_sqr / (pdf_sampled_sqr + pdf_other_sqr)
            }
        }
    }
}

impl SamplingIntegratorInterface for PathVolIntegrator {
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
        // The medium associated with a shape that we are currently in
        let mut active_medium_shape = None;
        let mut medium_entry_its = None;

        // We keep track of the relative index of refraction of the path
        let mut eta = 1.0;

        loop {
            // If no intersection was found we might still hit an environment map at depth 1
            if next_its.is_none() {
                if depth == 1 && self.envmap_visible {
                    if let Some((emitter_value, _)) = scene.lighthierarchy.eval_environment(ray) {
                        incident_rad += spectral_pdf.mis_weight() * throughput * emitter_value;
                    }
                }
                break;
            }
            // We can safely unwrap the intersection
            its = next_its.unwrap();

            // Handle the special case for the first bounce when we need to add the intersected emitter's contribution
            if depth == 1 {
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

            let active_medium = if depth == 1 {
                self.scene_medium.as_ref()
            } else {
                active_medium_shape
                    .as_ref()
                    .map(|shape: &ShapeRef| shape.medium().unwrap())
            };

            // If we just entered a new medium set the intersection as entry point
            if active_medium.is_some() && medium_entry_its.is_none() {
                medium_entry_its = Some(its.clone());
            }

            match active_medium.map_or(
                SampledDistance::OnSurface((1.0, Spectrum::from(1.0))),
                |medium| {
                    medium.sample_distance(
                        ray,
                        &its.pos,
                        sampler,
                        medium_entry_its.as_ref().unwrap(),
                    )
                },
            ) {
                SampledDistance::OnSurface((pdf_dist_surface, transmittance)) => {
                    /**** Surface Sampling ****/
                    // We reset the entry point intersection
                    medium_entry_its = None;

                    // Scale with weighted transmittance if going through a volume
                    throughput *= transmittance / pdf_dist_surface;

                    // Prepare a direct lighting record for direct light sampling and evaluation
                    let mut direct_light_rec = DirectLightRecord::from(&its);

                    /**** Emitter Sampling ****/

                    // Ignore emitter sampling for BSDFs that have no smooth lobes
                    if !(its.bsdf.lobes(&its) & BsdfLobe::SMOOTH).is_empty() {
                        // Create a new direct sampling record

                        // Sample a light
                        let emitted_rad = scene.lighthierarchy.sample_direct(
                            scene,
                            &mut direct_light_rec,
                            true,
                            sampler,
                        );

                        if !emitted_rad.is_zero() {
                            // set the outgoing direction to point to the emitter
                            let bsdf_rec = BsdfRecord::from_its(&its)
                                .with_wo(its.sh_frame.to_local(&direct_light_rec.dir.unwrap()));

                            // The eval function takes into account the cosine factor for the geometric term
                            // (the other cosine term is handled in the light hierarchy)
                            let bsdf_eval = its.bsdf.eval(&bsdf_rec);

                            if !bsdf_eval.is_zero() {
                                // Compute the probability of hypothetically sampling this direction with bsdf sampling
                                let bsdf_pdf = if direct_light_rec.measure == Measure::SolidAngle {
                                    its.bsdf.pdf(&bsdf_rec)
                                } else {
                                    SpectralPdf::zero()
                                };

                                // Get the probability that this direction was sampled
                                let emitter_pdf = direct_light_rec.pdf;

                                // The spectral weight does not include the current bsdf, we have to include it for
                                // an unbiased estimate of the direct light except for emitters with Dirac measures where
                                // the spectral pdf is unchanged.
                                let spectral_weight = if direct_light_rec.measure == Measure::Dirac
                                {
                                    spectral_pdf.mis_weight()
                                } else {
                                    (spectral_pdf * bsdf_pdf).mis_weight()
                                };

                                let mis_weight = mis_weight(emitter_pdf, bsdf_pdf);

                                // add the MIS weightted light contribution to the final estimate
                                incident_rad += spectral_weight
                                    * mis_weight
                                    * throughput
                                    * emitted_rad
                                    * bsdf_eval;
                            }
                        }
                    }

                    /**** BSDF Sampling ****/

                    // Sample a new direction from the bsdf and update the throughput accordingly */
                    let mut bsdf_rec = BsdfRecord::from_its(&its);
                    // Get the probability of sampling the direction as a byproduct of the sampling
                    let (bsdf_value, bsdf_pdf) = its.bsdf.sample_and_pdf(&mut bsdf_rec, sampler);

                    if bsdf_value.is_zero() {
                        break;
                    }

                    // Update the spectral pdfs' product (relevant for spectral only)
                    spectral_pdf *= bsdf_pdf;

                    // Update the throughput of the ray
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

                    // Check if the shape of the sampled bsdf has an associated medium
                    if its.shape.medium().is_some() {
                        // And if we enter the shape assign it
                        if its.geo_frame.n.dot(&ray.dir) <= 0.0 {
                            // Get a reference to the shape holding the medium
                            active_medium_shape = Some(its.shape);
                        } else {
                            // We leave the medium
                            active_medium_shape = None;
                        }
                    }

                    // Get the next possible intersection
                    next_its = scene.ray_intersect(ray);

                    let mut emitter_value = Spectrum::zero();
                    // Fill the direct light record and the value associated to it
                    if let Some(emit_its) = next_its.as_ref() {
                        if let Some(emitter) = emit_its.shape.emitter(scene) {
                            // Fill in the direct light record to later get the pdf from the light hierarchy
                            direct_light_rec = direct_light_rec
                                .fill_with_emit_its(emit_its, scene)
                                .with_measure(Measure::SolidAngle);

                            emitter_value = emitter.eval_position(
                                direct_light_rec.emit_pos_rec.as_ref().unwrap(),
                                ray,
                            );

                            // In case we are in a medium, compute the attenuated radiance due to transmittance
                            if let Some(medium_shape) = active_medium_shape {
                                let medium = medium_shape.medium().unwrap();

                                let transmittance = medium.eval_transmittance(
                                    &its.pos,
                                    &emit_its.pos,
                                    next_its.as_ref().unwrap(),
                                );
                                emitter_value *= transmittance;
                            }
                        }
                    } else {
                        // If no intersection was found we might still hit an environment map
                        if let Some((value, env_emitter)) =
                            scene.lighthierarchy.eval_environment(ray)
                        {
                            emitter_value = value;

                            // Fill in the direct light record to later get the pdf from the light hierarchy
                            direct_light_rec = direct_light_rec
                                .fill_with_env_emitter(env_emitter, &ray.dir)
                                .with_measure(Measure::SolidAngle);
                        }
                    }

                    // Add an MIS weighted contribution if there is any contribution
                    if !emitter_value.is_zero() {
                        // The probability of sampling a dirac distribution using light sampling is 0
                        let emitter_pdf = if !(bsdf_rec.sampled_lobe & (BsdfLobe::DIRAC)).is_empty()
                        {
                            SpectralPdf::zero()
                        } else {
                            scene.lighthierarchy.pdf_direct(&direct_light_rec, scene)
                        };

                        let spectral_weight = spectral_pdf.mis_weight();
                        let mis_weight = mis_weight(bsdf_pdf, emitter_pdf);
                        incident_rad += spectral_weight * mis_weight * throughput * emitter_value;
                    }
                }
                SampledDistance::InMedium(medium_rec) => {
                    /**** Volume Sampling ****/

                    throughput *= medium_rec.mu_s * medium_rec.transmittance / medium_rec.dist_pdf;

                    let mut phase_rec = PhaseRecord::from_medium_rec(&medium_rec);

                    let phase_function = medium_rec.medium.phase_function();
                    let (phase_value, phase_pdf) =
                        phase_function.sample_and_pdf(&mut phase_rec, sampler);

                    // We assume non-wavelength dependent phase-function for now
                    // TODO: handle close to 0 pdfs for very long path
                    spectral_pdf *= SpectralPdf::from(phase_pdf) / phase_pdf;
                    throughput *= phase_value;

                    ray.update_with(medium_rec.pos, phase_rec.wo.unwrap(), true);

                    // Get the next possible intersection
                    next_its = scene.ray_intersect(ray);

                    if let Some(emit_its) = &next_its {
                        if let Some(emitter) = emit_its.shape.emitter(scene) {
                            let emit_pos_rec = PositionRecord::from_its(emit_its);
                            let transmittance = medium_rec.medium.eval_transmittance(
                                &medium_rec.pos,
                                &emit_its.pos,
                                medium_entry_its.as_ref().unwrap(),
                            );

                            incident_rad += spectral_pdf.mis_weight()
                                * transmittance
                                * throughput
                                * emitter.eval_position(&emit_pos_rec, ray);
                        }
                    }
                }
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

        (incident_rad, None)
    }

    fn aov_descriptions(&self) -> Option<Vec<AovDescription>> {
        None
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
        mediums::homogeneous::HomogeneousConfig,
        scene::SceneEdit,
    };
    use std::collections::HashMap;

    impl UpdateWith<PathVolIntegratorConfig> for PathVolIntegrator {}

    impl ConfigurableUi for PathVolIntegratorConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::Context,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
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
                        )
                        .on_hover_text("'-1' indicates an unbounded max depth"),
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
                        )
                        .on_hover_text("'-1' desactivates the russian roulette"),
                        &mut update_parent,
                    );
                });

                if ui
                    .checkbox(&mut self.envmap_visible, "Envmap visibility")
                    .clicked()
                {
                    update_parent = true;
                }

                if let Some(medium) = &mut self.scene_medium {
                    let mut remove_medium = false;
                    ui.group(|ui| {
                        ui.colored_label(egui::Color32::from_rgb(100, 150, 250), "\tmedium");
                        ui.add_space(-4.0);
                        ui.separator();

                        ui.horizontal(|ui| {
                            if ui
                                .add(egui::Button::new(
                                    egui::RichText::new("🗑")
                                        .color(egui::Color32::from_rgb(200, 100, 100)),
                                ))
                                .on_hover_text("Remove the participating medium")
                                .clicked()
                            {
                                remove_medium = true;
                                update_parent = true;
                            }
                            if medium.configurable_ui(ui, ctx, scene_edits) {
                                update_parent = true;
                            }
                        });
                    });
                    if remove_medium {
                        self.scene_medium.take();
                    }
                } else {
                    if ui
                        .button("➕ ☁")
                        .on_hover_text("Add a participating medium")
                        .clicked()
                    {
                        self.scene_medium =
                            Some(MediumConfig::Homogeneous(HomogeneousConfig::default()));
                        update_parent = true;
                    }
                }
            });
            update_parent
        }
    }
}
