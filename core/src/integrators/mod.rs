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

#[enum_dispatch]
pub trait IntegratorInterface {
    /// The entry point to any algorithm that renders an image
    fn render(
        &self,
        render_job: &RenderJob,
        progress_sender: Option<&Sender<ProgressReport>>,
    ) -> Result<RenderSuccess, RenderError>;
}

impl Default for IntegratorConfig {
    fn default() -> Self {
        IntegratorConfig::Sampling(SamplingIntegratorConfig::Path(
            PathIntegratorConfig::default(),
        ))
    }
}

impl Configurable for IntegratorConfig {
    fn id(&self) -> TnkiConfigId {
        match &self {
            IntegratorConfig::Sampling(config) => config.id(),
            IntegratorConfig::Pssmlt(config) => config.id(),
        }
    }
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
                let integrator_initial_type;
                match self {
                    IntegratorConfig::Sampling(SamplingIntegratorConfig::Normals(_config)) => {
                        integrator_initial_type = IntegratorType::Normals;
                        ui.label("no parameters");
                    }
                    IntegratorConfig::Sampling(SamplingIntegratorConfig::AmbientOcclusion(
                        _config,
                    )) => {
                        integrator_initial_type = IntegratorType::AmbientOcclusion;
                        ui.label("no parameters");
                    }
                    IntegratorConfig::Sampling(SamplingIntegratorConfig::Path(config)) => {
                        integrator_initial_type = IntegratorType::Path;
                        egui::CollapsingHeader::new("Path Tracer")
                            .default_open(true)
                            .id_source(config.id())
                            .show(ui, |ui| {
                                if config.configurable_ui(ui, ctx, scene_edits) {
                                    new_config_tuple = Some((
                                        IntegratorConfig::Sampling(SamplingIntegratorConfig::Path(
                                            config.clone(),
                                        )),
                                        config.id(),
                                    ));
                                }
                            });
                    }
                    IntegratorConfig::Sampling(SamplingIntegratorConfig::PathBsdf(config)) => {
                        integrator_initial_type = IntegratorType::PathBsdf;
                        egui::CollapsingHeader::new("Path Tracer (BSDF Sampling Only)")
                            .default_open(true)
                            .id_source(config.id())
                            .show(ui, |ui| {
                                if config.configurable_ui(ui, ctx, scene_edits) {
                                    new_config_tuple = Some((
                                        IntegratorConfig::Sampling(
                                            SamplingIntegratorConfig::PathBsdf(config.clone()),
                                        ),
                                        config.id(),
                                    ));
                                }
                            });
                    }
                    IntegratorConfig::Sampling(SamplingIntegratorConfig::PathNee(config)) => {
                        integrator_initial_type = IntegratorType::PathNee;
                        egui::CollapsingHeader::new("Path Tracer (NEE Sampling Only)")
                            .default_open(true)
                            .id_source(config.id())
                            .show(ui, |ui| {
                                if config.configurable_ui(ui, ctx, scene_edits) {
                                    new_config_tuple = Some((
                                        IntegratorConfig::Sampling(
                                            SamplingIntegratorConfig::PathNee(config.clone()),
                                        ),
                                        config.id(),
                                    ));
                                }
                            });
                    }
                    IntegratorConfig::Sampling(SamplingIntegratorConfig::PathVol(config)) => {
                        integrator_initial_type = IntegratorType::PathVol;
                        egui::CollapsingHeader::new("Volumetric Path Tracer")
                            .default_open(true)
                            .id_source(config.id())
                            .show(ui, |ui| {
                                if config.configurable_ui(ui, ctx, scene_edits) {
                                    new_config_tuple = Some((
                                        IntegratorConfig::Sampling(
                                            SamplingIntegratorConfig::PathVol(config.clone()),
                                        ),
                                        config.id(),
                                    ));
                                }
                            });
                    }
                    IntegratorConfig::Pssmlt(config) => {
                        integrator_initial_type = IntegratorType::Pssmlt;
                        egui::CollapsingHeader::new("Primary Sample Space Metropolis")
                            .default_open(true)
                            .id_source(config.id())
                            .show(ui, |ui| {
                                if config.configurable_ui(ui, ctx, scene_edits) {
                                    new_config_tuple = Some((
                                        IntegratorConfig::Pssmlt(config.clone()),
                                        config.id(),
                                    ));
                                }
                            });
                    }
                };

                let mut integrator_replace = integrator_initial_type.clone();

                egui::ComboBox::from_id_source(format!("combobox : {:?}", self.id()))
                    .selected_text("Replace Integrator")
                    .width(145.0)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut integrator_replace,
                            IntegratorType::Path,
                            "Path Tracer",
                        );
                        ui.selectable_value(
                            &mut integrator_replace,
                            IntegratorType::PathBsdf,
                            "Path Tracer (BSDF Only)",
                        );
                        ui.selectable_value(
                            &mut integrator_replace,
                            IntegratorType::PathNee,
                            "Path Tracer (NEE Only)",
                        );
                        ui.selectable_value(
                            &mut integrator_replace,
                            IntegratorType::PathVol,
                            "Volumetric Path Tracer",
                        );
                        ui.selectable_value(
                            &mut integrator_replace,
                            IntegratorType::AmbientOcclusion,
                            "Ambient Occlusion",
                        );
                        ui.selectable_value(
                            &mut integrator_replace,
                            IntegratorType::Normals,
                            "Normals",
                        );
                        ui.selectable_value(
                            &mut integrator_replace,
                            IntegratorType::Pssmlt,
                            "Primary Sample Space Metropolis",
                        );
                    });

                if integrator_replace != integrator_initial_type {
                    let new_default_integrator = match integrator_replace {
                        IntegratorType::Path => IntegratorConfig::Sampling(
                            SamplingIntegratorConfig::Path(PathIntegratorConfig::default()),
                        ),
                        IntegratorType::PathBsdf => IntegratorConfig::Sampling(
                            SamplingIntegratorConfig::PathBsdf(PathBsdfIntegratorConfig::default()),
                        ),
                        IntegratorType::PathNee => IntegratorConfig::Sampling(
                            SamplingIntegratorConfig::PathNee(PathNeeIntegratorConfig::default()),
                        ),
                        IntegratorType::PathVol => IntegratorConfig::Sampling(
                            SamplingIntegratorConfig::PathVol(PathVolIntegratorConfig::default()),
                        ),
                        IntegratorType::AmbientOcclusion => {
                            IntegratorConfig::Sampling(SamplingIntegratorConfig::AmbientOcclusion(
                                AmbientOcclusionIntegratorConfig::default(),
                            ))
                        }
                        IntegratorType::Normals => IntegratorConfig::Sampling(
                            SamplingIntegratorConfig::Normals(NormalsIntegratorConfig::default()),
                        ),
                        IntegratorType::Pssmlt => {
                            IntegratorConfig::Pssmlt(PssmltIntegratorConfig::default())
                        }
                    };
                    new_config_tuple = Some((new_default_integrator.clone(), self.id()));
                    *self = new_default_integrator;
                }
            });

            if let Some((new_config, config_id)) = new_config_tuple {
                scene_edits.insert(
                    config_id,
                    Box::new(move |scene: &mut Scene, _id: TnkiConfigId| {
                        scene.replace_integrator(new_config)
                    }),
                );
            }
            false
        }
    }
}
