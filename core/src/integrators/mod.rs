pub mod pssmlt;
pub mod sampling;

use crossbeam_channel::Sender;

use crate::{
    base::configparsing::{Configurable, TnkiConfigId},
    gen_nested_enum_config,
    renderjob::{ProgressReport, RenderError, RenderJob, RenderSuccess},
};

pub use self::pssmlt::*;
pub use self::sampling::*;

#[enum_dispatch(IntegratorInterface)]
#[derive(Debug, Clone)]
pub enum Integrator {
    Sampling(SamplingIntegrator),
    Pssmlt(PssmltIntegrator),
}

gen_nested_enum_config!(IntegratorConfig for Integrator, {
    Sampling : SamplingIntegratorConfig,
    Pssmlt : PssmltIntegratorConfig,
});

impl Default for IntegratorConfig {
    fn default() -> Self {
        IntegratorConfig::Sampling(SamplingIntegratorConfig::default())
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
}

#[cfg(feature = "gui")]
mod gui {

    #[derive(PartialEq, Clone)]
    enum IntegratorType {
        Normals,
        AmbientOcclusion,
        Path,
        PathBsdf,
        PathNee,
        PathVol,
        Pssmlt,
    }

    use super::*;

    use crate::{
        base::configparsing::ui::ConfigurableUi,
        scene::{Scene, SceneEdit},
    };

    use std::collections::HashMap;

    impl ConfigurableUi for IntegratorConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut new_config_tuple = None;

            ui.set_width(ui.available_width());
            ui.vertical_centered_justified(|ui| {
                match self {
                    IntegratorConfig::Sampling(SamplingIntegratorConfig::Normals(_config)) => {
                        ui.label("no parameters");
                    }
                    IntegratorConfig::Sampling(SamplingIntegratorConfig::AmbientOcclusion(
                        _config,
                    )) => {
                        ui.label("no parameters");
                    }
                    IntegratorConfig::Sampling(SamplingIntegratorConfig::Path(config)) => {
                        egui::CollapsingHeader::new("Path Tracer")
                            .default_open(true)
                            .id_source(config.id())
                            .show(ui, |ui| {
                                if config.configurable_ui(ui, ctx, scene_edits) {
                                    new_config_tuple = Some(IntegratorConfig::Sampling(
                                        SamplingIntegratorConfig::Path(config.clone()),
                                    ));
                                }
                            });
                    }
                    IntegratorConfig::Sampling(SamplingIntegratorConfig::PathBsdf(config)) => {
                        egui::CollapsingHeader::new("Path Tracer (BSDF Sampling Only)")
                            .default_open(true)
                            .id_source(config.id())
                            .show(ui, |ui| {
                                if config.configurable_ui(ui, ctx, scene_edits) {
                                    new_config_tuple = Some(IntegratorConfig::Sampling(
                                        SamplingIntegratorConfig::PathBsdf(config.clone()),
                                    ));
                                }
                            });
                    }
                    IntegratorConfig::Sampling(SamplingIntegratorConfig::PathNee(config)) => {
                        egui::CollapsingHeader::new("Path Tracer (NEE Sampling Only)")
                            .default_open(true)
                            .id_source(config.id())
                            .show(ui, |ui| {
                                if config.configurable_ui(ui, ctx, scene_edits) {
                                    new_config_tuple = Some(IntegratorConfig::Sampling(
                                        SamplingIntegratorConfig::PathNee(config.clone()),
                                    ));
                                }
                            });
                    }
                    IntegratorConfig::Sampling(SamplingIntegratorConfig::PathVol(config)) => {
                        egui::CollapsingHeader::new("Volumetric Path Tracer")
                            .default_open(true)
                            .id_source(config.id())
                            .show(ui, |ui| {
                                if config.configurable_ui(ui, ctx, scene_edits) {
                                    new_config_tuple = Some(IntegratorConfig::Sampling(
                                        SamplingIntegratorConfig::PathVol(config.clone()),
                                    ));
                                }
                            });
                    }
                    IntegratorConfig::Pssmlt(config) => {
                        egui::CollapsingHeader::new("Primary Sample Space Metropolis")
                            .default_open(true)
                            .id_source(config.id())
                            .show(ui, |ui| {
                                if config.configurable_ui(ui, ctx, scene_edits) {
                                    new_config_tuple =
                                        Some(IntegratorConfig::Pssmlt(config.clone()));
                                }
                            });
                    }
                };

                let mut integrator_replace = None;

                egui::ComboBox::from_id_source(format!("combobox : {:?}", self.id()))
                    .selected_text("Replace Integrator")
                    .width(145.0)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut integrator_replace,
                            Some(IntegratorType::Path),
                            "Path Tracer",
                        );
                        ui.selectable_value(
                            &mut integrator_replace,
                            Some(IntegratorType::PathBsdf),
                            "Path Tracer (BSDF Only)",
                        );
                        ui.selectable_value(
                            &mut integrator_replace,
                            Some(IntegratorType::PathNee),
                            "Path Tracer (NEE Only)",
                        );
                        ui.selectable_value(
                            &mut integrator_replace,
                            Some(IntegratorType::PathVol),
                            "Volumetric Path Tracer",
                        );
                        ui.selectable_value(
                            &mut integrator_replace,
                            Some(IntegratorType::AmbientOcclusion),
                            "Ambient Occlusion",
                        );
                        ui.selectable_value(
                            &mut integrator_replace,
                            Some(IntegratorType::Normals),
                            "Normals",
                        );
                        ui.selectable_value(
                            &mut integrator_replace,
                            Some(IntegratorType::Pssmlt),
                            "Primary Sample Space Metropolis",
                        );
                    });

                if let Some(integrator_type) = integrator_replace {
                    let new_default_integrator = match integrator_type {
                        IntegratorType::Path => {
                            IntegratorConfig::Sampling(PathIntegratorConfig::default().into())
                        }
                        IntegratorType::PathBsdf => {
                            IntegratorConfig::Sampling(PathBsdfIntegratorConfig::default().into())
                        }
                        IntegratorType::PathNee => {
                            IntegratorConfig::Sampling(PathNeeIntegratorConfig::default().into())
                        }
                        IntegratorType::PathVol => {
                            IntegratorConfig::Sampling(PathVolIntegratorConfig::default().into())
                        }
                        IntegratorType::AmbientOcclusion => IntegratorConfig::Sampling(
                            AmbientOcclusionIntegratorConfig::default().into(),
                        ),
                        IntegratorType::Normals => {
                            IntegratorConfig::Sampling(NormalsIntegratorConfig::default().into())
                        }
                        IntegratorType::Pssmlt => PssmltIntegratorConfig::default().into(),
                    };
                    new_config_tuple = Some(new_default_integrator);
                }
            });

            if let Some(new_config) = new_config_tuple {
                let new_config_clone = new_config.clone();
                self.replace_with(new_config);
                scene_edits.insert(
                    new_config_clone.id(),
                    Box::new(move |scene: &mut Scene| scene.replace_integrator(new_config_clone)),
                );
            }
            false
        }
    }
}
