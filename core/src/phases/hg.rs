use super::PhaseFunctionInterface;
use crate::{
    base::{
        configparsing::TnkiConfigId,
        frame::Frame,
        records::{Measure, PhaseRecord},
        vector::Vector3f,
        ScalarFloat, INV_4PI, PI,
    },
    gen_struct_config,
    samplers::{Sampler, SamplerInterface},
};
use std::fmt::Debug;

#[cfg(feature = "forward_autodiff")]
use crate::base::FloatTrait;

/// A phase function that scatters lights based on the given parameter g,
/// the mean cosine. g takes value bettween -1 and 1, where -1 indicate strong
/// backscattering and 1 strong forward scattering. A value of 0 corresponds to an
/// isotropic phase function.
#[derive(Clone, Debug)]
pub struct HenyeyGreenstein {
    /// The mean cosine use
    g: ScalarFloat,
    /// A unique id in sync with the associated configuration
    config_id: TnkiConfigId,
}

gen_struct_config!(HenyeyGreensteinConfig for HenyeyGreenstein, {
    g:ScalarFloat = 0.0,
});

impl From<HenyeyGreensteinConfig> for HenyeyGreenstein {
    /// Constructs an isotropic phase function
    fn from(config: HenyeyGreensteinConfig) -> HenyeyGreenstein {
        HenyeyGreenstein {
            g: config.g,
            config_id: config.id,
        }
    }
}

impl PhaseFunctionInterface for HenyeyGreenstein {
    fn sample(&self, phase_rec: &mut PhaseRecord, sampler: &mut Sampler) -> ScalarFloat {
        let sample = sampler.next_2d();

        let cos_theta = if self.g.abs() < 1e-3 {
            // First order taylor approximation is linear in theta for cos(theta) and theta small
            1.0 - 2.0 * sample.x
        } else {
            let sqr_term = (1.0 - self.g * self.g) / (1.0 - self.g + 2.0 * self.g * sample.x);
            (1.0 + self.g * self.g - sqr_term * sqr_term) / (2.0 * self.g)
        };

        let sin_theta = (1.0 - cos_theta * cos_theta).max(0.0).sqrt();

        let phi = 2.0 * PI * sample.y;
        let (sin_phi, cos_phi) = phi.sin_cos();

        // Compute the sampled direction in local coordinates and convert to world coordinates
        phase_rec.wo = Some(Frame::from_vector(-phase_rec.wi).to_world(&Vector3f::new(
            sin_theta * cos_phi,
            sin_theta * sin_phi,
            cos_theta,
        )));

        // We always perform ideal importance sampling of the phase function
        1.0
    }

    fn eval(&self, phase_rec: &PhaseRecord) -> ScalarFloat {
        if phase_rec.measure != Measure::SolidAngle {
            return 0.0;
        }
        let wo = phase_rec
            .wo
            .expect("Cannot evaluate the record for an unkown outgoing direction");
        let denom = 1.0 + self.g * self.g + 2.0 * self.g * phase_rec.wi.dot(&wo);
        INV_4PI * (1.0 - self.g * self.g) / (denom * denom.sqrt())
    }

    fn pdf(&self, phase_rec: &PhaseRecord) -> ScalarFloat {
        self.eval(phase_rec)
    }

    fn sample_and_pdf(
        &self,
        phase_rec: &mut PhaseRecord,
        sampler: &mut Sampler,
    ) -> (ScalarFloat, ScalarFloat) {
        // Note that the phase rec is guaranteed to be filled by the call the sample
        (self.sample(phase_rec, sampler), self.eval(phase_rec))
    }

    fn config_id(&self) -> TnkiConfigId {
        self.config_id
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

    impl UpdateWith<HenyeyGreensteinConfig> for HenyeyGreenstein {}

    impl ConfigurableUi for HenyeyGreensteinConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::CtxRef,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;
            ui.horizontal(|ui| {
                ui.label("g : ").on_hover_text("Mean Cosine");
                update_on_drag_or_lost_focus(
                    ui.add(
                        egui::DragValue::new(&mut self.g)
                            .speed(0.01)
                            .clamp_range(-0.99999..=0.99999),
                    ),
                    &mut update_parent,
                );
            });

            update_parent
        }
    }
}
