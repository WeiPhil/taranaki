use crate::{
    base::{
        ray::Ray,
        records::{BsdfRecord, PositionRecord},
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
pub struct PathBsdfIntegrator {
    /// Maximum number of bounces before terminating a path
    max_depth: Int,
    /// Russian roulette starting depth (-1 = never use russian roulette)
    rr_start_depth: Int,
    /// Should we account for direct hits on environment maps or not ?
    envmap_visible: bool,
}

gen_struct_config!(PathBsdfIntegratorConfig for PathBsdfIntegrator, {
    max_depth: Int = -1,
    rr_start_depth: Int = 5,
    envmap_visible: bool = true,
});

impl From<PathBsdfIntegratorConfig> for PathBsdfIntegrator {
    fn from(config: PathBsdfIntegratorConfig) -> PathBsdfIntegrator {
        PathBsdfIntegrator {
            max_depth: config.max_depth,
            rr_start_depth: config.rr_start_depth,
            envmap_visible: config.envmap_visible,
        }
    }
}

impl SamplingIntegratorInterface for PathBsdfIntegrator {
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
        let mut depth = 1;
        let mut incident_rad = Spectrum::zero();
        // We keep track of the relative index of refraction of the path
        let mut eta = 1.0;

        loop {
            if let Some(its) = scene.ray_intersect(ray) {
                if let Some(emitter) = its.shape.emitter(scene) {
                    // if we hit a light, add it's contribution
                    let emit_pos_rec = PositionRecord::from_its(&its);

                    incident_rad += spectral_pdf.mis_weight()
                        * throughput
                        * emitter.eval_position(&emit_pos_rec, ray);
                }

                if depth >= self.max_depth && self.max_depth >= 0 {
                    break;
                }
                let mut bsdf_rec = BsdfRecord::from_its(&its);

                let (bsdf_value, bsdf_pdf) = its.bsdf.sample_and_pdf(&mut bsdf_rec, sampler);

                if bsdf_value.is_zero() {
                    break;
                }

                // if an outgoing direction was successfully sampled
                if let Some(wo) = bsdf_rec.wo {
                    ray.update_with(its.pos, its.sh_frame.to_world(&wo), true);
                }

                // Update the spectral pdfs' product (relevant for spectral only)
                spectral_pdf *= bsdf_pdf;

                throughput *= bsdf_value;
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
            } else if let Some((emitter_value, _)) = scene.lighthierarchy.eval_environment(ray) {
                if depth != 1 || self.envmap_visible {
                    // If no intersection was found we might still hit an environment map
                    incident_rad += spectral_pdf.mis_weight() * throughput * emitter_value;
                }
                break;
            } else {
                break;
            }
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

    impl UpdateWith<PathBsdfIntegratorConfig> for PathBsdfIntegrator {}

    impl ConfigurableUi for PathBsdfIntegratorConfig {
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
