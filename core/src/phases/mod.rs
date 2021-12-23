pub mod hg;
pub mod isotropic;

use crate::{
    base::{
        configparsing::{Configurable, TnkiConfigId},
        records::PhaseRecord,
        Float,
    },
    gen_enum_config,
    samplers::Sampler,
};

use self::hg::*;
use self::isotropic::*;

#[enum_dispatch(PhaseFunctionInterface)]
#[derive(Debug, Clone)]
pub enum PhaseFunction {
    Isotropic(Isotropic),
    HenyeyGreenstein(HenyeyGreenstein),
}

gen_enum_config!(PhaseFunctionConfig for PhaseFunction, {
    Isotropic as "isotropic" : IsotropicConfig,
    HenyeyGreenstein as "hg" : HenyeyGreensteinConfig,
});

impl Default for PhaseFunctionConfig {
    fn default() -> Self {
        PhaseFunctionConfig::Isotropic(IsotropicConfig::default())
    }
}

#[enum_dispatch]
pub trait PhaseFunctionInterface {
    /// Samples a direction from the phase function.
    fn sample(&self, phase_rec: &mut PhaseRecord, sample: &mut Sampler) -> Float;

    /// Evaluates the phase function for the given incoming direction in the phase record.
    fn eval(&self, phase_rec: &PhaseRecord) -> Float;

    /// Returns the probability density function value of the sampled outgoing direction.
    fn pdf(&self, phase_rec: &PhaseRecord) -> Float;

    /**     
     *  Samples a direction from the phase function and returns the pdf as a byproduct.
     *  This is usefull when doing multiple importance sampling
     */
    fn sample_and_pdf(&self, phase_rec: &mut PhaseRecord, sampler: &mut Sampler) -> (Float, Float);

    /// Returns the unique id of the configuration used to create the bsdf
    fn config_id(&self) -> TnkiConfigId;
}

impl Configurable for PhaseFunctionConfig {
    fn id(&self) -> TnkiConfigId {
        match &self {
            PhaseFunctionConfig::Isotropic(config) => config.id(),
            PhaseFunctionConfig::HenyeyGreenstein(config) => config.id(),
        }
    }
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;

    use crate::{
        base::configparsing::ui::ConfigurableUi,
        scene::{Scene, SceneEdit},
    };

    use std::collections::HashMap;

    #[derive(PartialEq, Copy, Clone)]
    enum PhaseFunctionType {
        Isotropic,
        HenyeyGreenstein,
    }

    impl ConfigurableUi for PhaseFunctionConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut changed_phase = false;

            let mut phase_initial_type = PhaseFunctionType::Isotropic;

            ui.set_width(ui.available_width());
            ui.vertical_centered_justified(|ui| {
                match self {
                    PhaseFunctionConfig::Isotropic(config) => {
                        egui::CollapsingHeader::new("Isotropic Phase Function")
                            .id_source(config.id())
                            .show(ui, |ui| {
                                phase_initial_type = PhaseFunctionType::Isotropic;
                                if config.configurable_ui(ui, ctx, scene_edits) {
                                    changed_phase = true;
                                }
                            });
                    }
                    PhaseFunctionConfig::HenyeyGreenstein(config) => {
                        egui::CollapsingHeader::new("Henyey Greenstein Phase Function")
                            .id_source(config.id())
                            .show(ui, |ui| {
                                phase_initial_type = PhaseFunctionType::HenyeyGreenstein;
                                if config.configurable_ui(ui, ctx, scene_edits) {
                                    changed_phase = true;
                                }
                            });
                    }
                };
            });

            let mut phase_replace = phase_initial_type;

            ui.add_space(4.0);
            egui::ComboBox::from_id_source(format!("combobox_phase_function_{:?}", self.id()))
                .selected_text("Replace Phase Function")
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut phase_replace,
                        PhaseFunctionType::Isotropic,
                        "Isotropic",
                    );
                    ui.selectable_value(
                        &mut phase_replace,
                        PhaseFunctionType::HenyeyGreenstein,
                        "Henyey Greenstein",
                    );
                });

            let new_config_tuple = if phase_replace != phase_initial_type {
                let new_default_phase = match phase_replace {
                    PhaseFunctionType::Isotropic => {
                        PhaseFunctionConfig::Isotropic(IsotropicConfig::default())
                    }
                    PhaseFunctionType::HenyeyGreenstein => {
                        PhaseFunctionConfig::HenyeyGreenstein(HenyeyGreensteinConfig::default())
                    }
                };
                let old_config_id = self.id();
                *self = new_default_phase.clone();
                Some((new_default_phase, old_config_id))
            } else if changed_phase {
                Some((self.clone(), self.id()))
            } else {
                None
            };

            if let Some((new_config, config_id)) = new_config_tuple {
                scene_edits.insert(
                    config_id,
                    Box::new(move |scene: &mut Scene, id: TnkiConfigId| {
                        scene.replace_phase(id, new_config)
                    }),
                );
            }

            false
        }
    }
}
