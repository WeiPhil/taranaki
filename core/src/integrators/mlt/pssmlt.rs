use super::MltIntegratorInterface;
use crate::gen_struct_config;
use crate::samplers::Sampler;
use crate::{
    base::ray::Ray,
    base::spectrum::Spectrum,
    integrators::{
        PathIntegratorConfig, SamplingIntegrator, SamplingIntegratorConfig,
        SamplingIntegratorInterface,
    },
    scene::Scene,
};

#[derive(Debug, Clone)]
pub struct PssmltIntegrator {
    nested_integrator: SamplingIntegrator,
}

gen_struct_config!(PssmltIntegratorConfig for PssmltIntegrator, {
    nested_integrator: SamplingIntegratorConfig where "default_nested_integrator" = SamplingIntegratorConfig::Path(PathIntegratorConfig::default())
});

impl PssmltIntegrator {
    pub fn new(config: PssmltIntegratorConfig) -> PssmltIntegrator {
        PssmltIntegrator {
            nested_integrator: config.nested_integrator.into(),
        }
    }
}

impl MltIntegratorInterface for PssmltIntegrator {
    fn sample(&self, ray: &mut Ray, scene: &Scene, sampler: &mut Sampler) -> Spectrum {
        self.nested_integrator.sample(ray, scene, sampler)
    }
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;
    use crate::{
        base::configparsing::{ui::ConfigurableUi, TnkiConfigId},
        scene::SceneEdit,
    };
    use std::collections::HashMap;

    impl ConfigurableUi for PssmltIntegratorConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.group(|ui| {
                ui.colored_label(
                    egui::Color32::from_rgb(100, 150, 250),
                    "\tnested integrator",
                );
                ui.add_space(-4.0);
                ui.separator();
                if self.nested_integrator.configurable_ui(ui, ctx, scene_edits) {
                    update_parent = true;
                }
            });
            update_parent
        }
    }
}
