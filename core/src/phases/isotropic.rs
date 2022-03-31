use super::PhaseFunctionInterface;
use crate::{
    base::{
        configparsing::TnkiConfigId,
        records::{Measure, PhaseRecord},
        warp, ScalarFloat,
    },
    gen_struct_config,
    samplers::{Sampler, SamplerInterface},
};
use std::fmt::Debug;

/// An isotropic phase function that scatters lights in all direction with
/// equal probability. This model usually doesn't approximate arbitrary mediums
/// but is simple and fast to evaluate.
#[derive(Clone, Debug)]
pub struct Isotropic {
    /// A unique id in sync with the associated configuration
    config_id: TnkiConfigId,
}

gen_struct_config!(IsotropicConfig for Isotropic);

impl From<IsotropicConfig> for Isotropic {
    /// Constructs an isotropic phase function
    fn from(config: IsotropicConfig) -> Isotropic {
        Isotropic {
            config_id: config.id,
        }
    }
}

impl PhaseFunctionInterface for Isotropic {
    fn sample(&self, phase_rec: &mut PhaseRecord, sampler: &mut Sampler) -> ScalarFloat {
        phase_rec.wo = Some(warp::square_to_uniform_sphere(sampler.next_2d()));
        // eval/pdf
        1.0
    }

    fn eval(&self, phase_rec: &PhaseRecord) -> ScalarFloat {
        if phase_rec.measure != Measure::SolidAngle {
            return 0.0;
        }
        warp::square_to_uniform_sphere_pdf()
    }

    fn pdf(&self, phase_rec: &PhaseRecord) -> ScalarFloat {
        self.eval(phase_rec)
    }

    fn sample_and_pdf(
        &self,
        phase_rec: &mut PhaseRecord,
        sampler: &mut Sampler,
    ) -> (ScalarFloat, ScalarFloat) {
        phase_rec.wo = Some(warp::square_to_uniform_sphere(sampler.next_2d()));

        (1.0, warp::square_to_uniform_sphere_pdf())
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
            ui::{ConfigurableUi, UpdateWith},
            TnkiConfigId,
        },
        scene::SceneEdit,
    };
    use std::collections::HashMap;

    impl UpdateWith<IsotropicConfig> for Isotropic {}

    impl ConfigurableUi for IsotropicConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::CtxRef,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            ui.label("no parameters");
            false
        }
    }
}
