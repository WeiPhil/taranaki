pub mod isotropic;

use crate::{
    base::{
        configparsing::{Configurable, TnkiConfigId},
        records::PhaseRecord,
        spectrum::Spectrum,
        Float,
    },
    gen_enum_config,
    samplers::Sampler,
};

use self::isotropic::*;

#[enum_dispatch(PhaseFunctionInterface)]
#[derive(Debug, Clone)]
pub enum PhaseFunction {
    Isotropic(Isotropic),
}

gen_enum_config!(PhaseFunctionConfig for PhaseFunction, {
    Isotropic as "isotropic" : IsotropicConfig,
});

#[enum_dispatch]
pub trait PhaseFunctionInterface {
    /**     
     *  Samples a direction from the phase function and returns fr/pdf.
     *  (fr : reflection function)
     */
    fn sample(&self, phase_rec: &mut PhaseRecord, sample: &mut Sampler) -> Spectrum;

    /**     
     *  Evaluates a given set of incoming and outgoing direction for the BSDF
     *  and returns fr * cos(theta).
     */
    fn eval(&self, phase_rec: &PhaseRecord) -> Spectrum;

    /**     
     *  Returns the probability density function value for the sampled outgoing direction.
     */
    fn pdf(&self, phase_rec: &PhaseRecord) -> Float;

    /**     
     *  Samples a direction from the phase function and returns the pdf as a byproduct.
     *  This is usefull when doing multiple importance sampling
     */
    fn sample_and_pdf(
        &self,
        phase_rec: &mut PhaseRecord,
        sampler: &mut Sampler,
    ) -> (Spectrum, Float);

    /// Returns the unique id of the configuration used to create the bsdf
    fn config_id(&self) -> TnkiConfigId;
}

impl Configurable for PhaseFunctionConfig {
    fn id(&self) -> TnkiConfigId {
        match &self {
            PhaseFunctionConfig::Isotropic(config) => config.id(),
        }
    }
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;

    use crate::{base::configparsing::ui::ConfigurableUi, scene::SceneEdit};

    use std::collections::HashMap;

    impl ConfigurableUi for PhaseFunctionConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.set_width(ui.available_width());
            ui.vertical_centered_justified(|ui| {
                match self {
                    PhaseFunctionConfig::Isotropic(config) => {
                        egui::CollapsingHeader::new("Isotropic Phase Function")
                            .id_source(config.id())
                            .show(ui, |ui| {
                                if config.configurable_ui(ui, ctx, scene_edits) {
                                    update_parent = true;
                                }
                            });
                    }
                };
            });

            update_parent
        }
    }
}
