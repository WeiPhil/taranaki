pub mod ao;
pub mod normals;
pub mod path;
pub mod pathbsdf;
pub mod pathnee;
pub mod pathvol;
pub mod pssmlt;

use crate::{
    base::{
        configparsing::{Configurable, TnkiConfigId},
        ray::Ray,
        spectrum::Spectrum,
    },
    gen_enum_config,
    samplers::Sampler,
    scene::Scene,
};

use self::ao::*;
use self::normals::*;
use self::path::*;
use self::pathbsdf::*;
use self::pathnee::*;
use self::pathvol::*;
use self::pssmlt::*;

#[derive(Debug, Clone)]
pub enum Integrator {
    Sampling(SamplingIntegrator),
}

gen_enum_config!(IntegratorConfig for Integrator, {
    Sampling as "sampling" : SamplingIntegratorConfig,
});

#[enum_dispatch(SamplingIntegratorInterface)]
#[derive(Debug, Clone)]
pub enum SamplingIntegrator {
    Normals(NormalsIntegrator),
    AmbientOcclusion(AmbientOcclusionIntegrator),
    Path(PathIntegrator),
    PathBsdf(PathBsdfIntegrator),
    PathNee(PathNeeIntegrator),
    PathVol(PathVolIntegrator),
    Pssmlt(PssmltIntegrator),
}

gen_enum_config!(SamplingIntegratorConfig for SamplingIntegrator, {
    Normals as "normals" : NormalsIntegratorConfig,
    AmbientOcclusion as "ao" : AmbientOcclusionIntegratorConfig,
    Path as "path" : PathIntegratorConfig,
    PathBsdf as "pathbsdf" : PathBsdfIntegratorConfig,
    PathNee as "pathnee" : PathNeeIntegratorConfig,
    PathVol as "pathvol" : PathVolIntegratorConfig,
    Pssmlt as "pssmlt" : PssmltIntegratorConfig,
});

#[enum_dispatch]
pub trait SamplingIntegratorInterface {
    fn sample(&self, ray: &mut Ray, scene: &Scene, sampler: &mut Sampler) -> Spectrum;
}

impl Configurable for IntegratorConfig {
    fn id(&self) -> TnkiConfigId {
        match &self {
            IntegratorConfig::Sampling(config) => config.id(),
        }
    }
}

impl Configurable for SamplingIntegratorConfig {
    fn id(&self) -> TnkiConfigId {
        match &self {
            SamplingIntegratorConfig::PathVol(config) => config.id(),
            SamplingIntegratorConfig::Path(config) => config.id(),
            SamplingIntegratorConfig::PathBsdf(config) => config.id(),
            SamplingIntegratorConfig::PathNee(config) => config.id(),
            SamplingIntegratorConfig::AmbientOcclusion(config) => config.id(),
            SamplingIntegratorConfig::Normals(config) => config.id(),
            SamplingIntegratorConfig::Pssmlt(config) => config.id(),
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

    impl ConfigurableUi for SamplingIntegratorConfig {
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
                    SamplingIntegratorConfig::Normals(_config) => {
                        integrator_initial_type = IntegratorType::Normals;
                        ui.label("no parameters");
                    }
                    SamplingIntegratorConfig::AmbientOcclusion(_config) => {
                        integrator_initial_type = IntegratorType::AmbientOcclusion;
                        ui.label("no parameters");
                    }
                    SamplingIntegratorConfig::Path(config) => {
                        integrator_initial_type = IntegratorType::Path;
                        egui::CollapsingHeader::new("Path Tracer")
                            .default_open(true)
                            .id_source(config.id())
                            .show(ui, |ui| {
                                if config.configurable_ui(ui, ctx, scene_edits) {
                                    new_config_tuple = Some((
                                        SamplingIntegratorConfig::Path(config.clone()),
                                        config.id(),
                                    ));
                                }
                            });
                    }
                    SamplingIntegratorConfig::PathBsdf(config) => {
                        integrator_initial_type = IntegratorType::PathBsdf;
                        egui::CollapsingHeader::new("Path Tracer (BSDF Sampling Only)")
                            .default_open(true)
                            .id_source(config.id())
                            .show(ui, |ui| {
                                if config.configurable_ui(ui, ctx, scene_edits) {
                                    new_config_tuple = Some((
                                        SamplingIntegratorConfig::PathBsdf(config.clone()),
                                        config.id(),
                                    ));
                                }
                            });
                    }
                    SamplingIntegratorConfig::PathNee(config) => {
                        integrator_initial_type = IntegratorType::PathNee;
                        egui::CollapsingHeader::new("Path Tracer (NEE Sampling Only)")
                            .default_open(true)
                            .id_source(config.id())
                            .show(ui, |ui| {
                                if config.configurable_ui(ui, ctx, scene_edits) {
                                    new_config_tuple = Some((
                                        SamplingIntegratorConfig::PathNee(config.clone()),
                                        config.id(),
                                    ));
                                }
                            });
                    }
                    SamplingIntegratorConfig::PathVol(config) => {
                        integrator_initial_type = IntegratorType::PathVol;
                        egui::CollapsingHeader::new("Volumetric Path Tracer")
                            .default_open(true)
                            .id_source(config.id())
                            .show(ui, |ui| {
                                if config.configurable_ui(ui, ctx, scene_edits) {
                                    new_config_tuple = Some((
                                        SamplingIntegratorConfig::PathVol(config.clone()),
                                        config.id(),
                                    ));
                                }
                            });
                    }
                    SamplingIntegratorConfig::Pssmlt(config) => {
                        integrator_initial_type = IntegratorType::Pssmlt;
                        egui::CollapsingHeader::new("Primary Sample Space Metropolis")
                            .default_open(true)
                            .id_source(config.id())
                            .show(ui, |ui| {
                                ui.label("no parameters");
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
                        IntegratorType::Path => {
                            SamplingIntegratorConfig::Path(PathIntegratorConfig::default())
                        }
                        IntegratorType::PathBsdf => {
                            SamplingIntegratorConfig::PathBsdf(PathBsdfIntegratorConfig::default())
                        }
                        IntegratorType::PathNee => {
                            SamplingIntegratorConfig::PathNee(PathNeeIntegratorConfig::default())
                        }
                        IntegratorType::PathVol => {
                            SamplingIntegratorConfig::PathVol(PathVolIntegratorConfig::default())
                        }
                        IntegratorType::AmbientOcclusion => {
                            SamplingIntegratorConfig::AmbientOcclusion(
                                AmbientOcclusionIntegratorConfig::default(),
                            )
                        }
                        IntegratorType::Normals => {
                            SamplingIntegratorConfig::Normals(NormalsIntegratorConfig::default())
                        }
                        IntegratorType::Pssmlt => {
                            SamplingIntegratorConfig::Pssmlt(PssmltIntegratorConfig::default())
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
                        scene.replace_sampling_integrator(new_config)
                    }),
                );
            }
            false
        }
    }
}
