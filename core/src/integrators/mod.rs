pub mod pssmlt;
pub mod sampling;

use crossbeam_channel::Sender;

use crate::{
    film::AovDescription,
    gen_nested_enum_config,
    renderjob::{ProgressReport, RenderError, RenderJob, RenderSuccess},
};

pub use self::{pssmlt::*, sampling::*};

#[enum_dispatch(IntegratorInterface)]
#[derive(Debug, Clone)]
pub enum Integrator {
    SamplingIntegrator,
    PssmltIntegrator,
}

gen_nested_enum_config!(IntegratorConfig for Integrator, {
    SamplingIntegrator : SamplingIntegratorConfig,
    PssmltIntegrator : PssmltIntegratorConfig,
});

impl Default for IntegratorConfig {
    fn default() -> Self {
        IntegratorConfig::SamplingIntegrator(SamplingIntegratorConfig::default())
    }
}

#[enum_dispatch]
pub trait IntegratorInterface {
    /// The entry point to any algorithm that renders an image
    fn render(
        &self,
        render_job: &RenderJob,
        progress_sender: Option<&Sender<ProgressReport>>,
    ) -> Result<RenderSuccess, RenderError>;

    fn aov_descriptions(&self) -> Option<Vec<AovDescription>>;
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;

    use crate::{
        base::configparsing::{ui::ConfigurableUi, Configurable, TnkiConfigId},
        enum_config_collapsing_header_configurable_uis,
        scene::{Scene, SceneEdit},
        selectable_enum_config_types,
    };

    use std::collections::HashMap;

    impl ConfigurableUi for IntegratorConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::Context,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let integrator_id = self.id();
            let mut integrator_updated = false;

            let mut new_integrator_config = None;

            ui.set_width(ui.available_width());
            ui.vertical_centered_justified(|ui| {
                if let IntegratorConfig::SamplingIntegrator(sampling_config) = self {
                    enum_config_collapsing_header_configurable_uis!(
                        sampling_config,
                        ui,
                        ctx,
                        scene_edits,
                        integrator_updated,
                        SamplingIntegratorConfig,
                        SamplingIntegratorType,
                        [
                            PathIntegrator,
                            PathGradIntegrator,
                            PathBsdfIntegrator,
                            PathNeeIntegrator,
                            PathVolIntegrator,
                            AoIntegrator,
                            NormalsIntegrator,
                        ]
                    );
                } else {
                    enum_config_collapsing_header_configurable_uis!(
                        self,
                        ui,
                        ctx,
                        scene_edits,
                        integrator_updated,
                        IntegratorConfig,
                        IntegratorType,
                        [PssmltIntegrator]
                    );
                }

                let mut pssmlt_integ_replace = None;
                let mut sampling_integ_replace = None;

                egui::ComboBox::from_id_source(format!("combobox : {:?}", integrator_id))
                    .selected_text("Replace Integrator")
                    .width(145.0)
                    .show_ui(ui, |ui| {
                        selectable_enum_config_types!(
                            ui,
                            sampling_integ_replace,
                            SamplingIntegratorType,
                            [
                                PathIntegrator,
                                PathGradIntegrator,
                                PathBsdfIntegrator,
                                PathNeeIntegrator,
                                PathVolIntegrator,
                                AoIntegrator,
                                NormalsIntegrator,
                            ]
                        );
                        ui.selectable_value(
                            &mut pssmlt_integ_replace,
                            Some(IntegratorType::PssmltIntegrator),
                            IntegratorType::PssmltIntegrator.to_string(),
                        );
                    });

                if let Some(sampling_integrator_type) = sampling_integ_replace {
                    new_integrator_config = Some(IntegratorConfig::SamplingIntegrator(
                        sampling_integrator_type.into_default_config(),
                    ));
                } else if let Some(pssmlt_integrator_type) = pssmlt_integ_replace {
                    new_integrator_config = Some(pssmlt_integrator_type.into_default_config());
                }
            });

            if let Some(new_config) = new_integrator_config {
                let new_config_clone = new_config.clone();
                *self = new_config;
                scene_edits.insert(
                    new_config_clone.id(),
                    Box::new(move |scene: &mut Scene| scene.replace_integrator(new_config_clone)),
                );
            } else if integrator_updated {
                let updated_config = self.clone();
                scene_edits.insert(
                    updated_config.id(),
                    Box::new(move |scene: &mut Scene| scene.update_integrator(updated_config)),
                );
            }
            false
        }
    }
}
