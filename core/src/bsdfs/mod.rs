pub mod bumpmap;
pub mod conductor;
pub mod dielectric;
pub mod diffuse;
pub mod doublesided;
pub mod normalmap;
pub mod null;
pub mod roughconductor;
pub mod roughdielectric;
pub mod roughplastic;
pub mod sellmeier;

pub use self::{
    bumpmap::*, conductor::*, dielectric::*, diffuse::*, doublesided::*, normalmap::*, null::*,
    roughconductor::*, roughdielectric::*, roughplastic::*, sellmeier::*,
};

use crate::{
    base::records::{BsdfLobe, BsdfRecord},
    base::{
        configparsing::{Configurable, TnkiConfigId},
        spectrum::Spectrum,
        Float,
    },
    gen_enum_config,
    samplers::Sampler,
};
use std::fmt::Debug;

/// A generic Bsdf enum to store concrete types that implement the BsdfPlugin trait
#[enum_dispatch(BsdfPlugin)]
#[derive(Debug, Clone)]
pub enum Bsdf {
    Dielectric(Dielectric),
    RoughDielectric(RoughDielectric),
    Diffuse(Diffuse),
    RoughPlastic(RoughPlastic),
    Conductor(Conductor),
    RoughConductor(RoughConductor),
    Null(Null),
    BumpMap(BumpMap),
    NormalMap(NormalMap),
    DoubleSided(DoubleSided),
    Sellmeier(Sellmeier),
}

gen_enum_config!(BsdfConfig for Bsdf, {
    Dielectric as "dielectric" : DielectricConfig,
    RoughDielectric as "roughdielectric" : RoughDielectricConfig,
    Conductor as "conductor" : ConductorConfig,
    Diffuse as "diffuse" : DiffuseConfig,
    RoughPlastic as "roughplastic" : RoughPlasticConfig,
    RoughConductor as "roughconductor" : RoughConductorConfig,
    Null as "null" : NullConfig,
    BumpMap as "bumpmap" : BumpMapConfig,
    NormalMap as "normalmap" : NormalMapConfig,
    DoubleSided as "doublesided" : DoubleSidedConfig,
    Sellmeier as "sellmeier" : SellmeierConfig,
});

impl Configurable for BsdfConfig {
    fn id(&self) -> TnkiConfigId {
        match &self {
            BsdfConfig::Dielectric(config) => config.id(),
            BsdfConfig::RoughDielectric(config) => config.id(),
            BsdfConfig::Diffuse(config) => config.id(),
            BsdfConfig::RoughPlastic(config) => config.id(),
            BsdfConfig::Conductor(config) => config.id(),
            BsdfConfig::RoughConductor(config) => config.id(),
            BsdfConfig::Null(config) => config.id(),
            BsdfConfig::BumpMap(config) => config.id(),
            BsdfConfig::NormalMap(config) => config.id(),
            BsdfConfig::DoubleSided(config) => config.id(),
            BsdfConfig::Sellmeier(config) => config.id(),
        }
    }
}

#[enum_dispatch]
pub trait BsdfPlugin {
    /**     
     *  Samples a direction from a BSDF and returns fr/pdf * cos(theta).
     *  (fr : reflection function)
     */
    fn sample(&self, bsdf_rec: &mut BsdfRecord, sample: &mut Sampler) -> Spectrum;

    /**     
     *  Evaluates a given set of incoming and outgoing direction for the BSDF
     *  and returns fr * cos(theta).
     */
    fn eval(&self, bsdf_rec: &BsdfRecord) -> Spectrum;

    /**     
     *  Returns the probability density function value for the sampled outgoing direction.
     */
    fn pdf(&self, bsdf_rec: &BsdfRecord) -> Float;

    /**     
     *  Samples a direction from the BSDF and returns the pdf as a byproduct.
     *  This is usefull when doing multiple importance sampling
     */
    fn sample_and_pdf(&self, bsdf_rec: &mut BsdfRecord, sampler: &mut Sampler)
        -> (Spectrum, Float);

    /**     
     *  Returns the samplable components of this BSDF, usefull e.g to avoid sampling the
     *  light hierarchy for dirac distributions or particular queries that only work on
     *  certain types of BSDFs
     */
    fn lobes(&self) -> BsdfLobe;

    /// Returns the unique id of the configuration used to create the bsdf
    fn config_id(&self) -> TnkiConfigId;
}

#[cfg(feature = "gui")]
mod gui {

    #[derive(PartialEq, Clone)]
    enum BsdfType {
        Dielectric,
        RoughDielectric,
        Diffuse,
        RoughPlastic,
        Conductor,
        RoughConductor,
        Null,
        BumpMap,
        NormalMap,
        DoubleSided,
        Sellmeier,
    }

    use super::*;

    use crate::{
        base::configparsing::ConfigurableUi,
        scene::{Scene, SceneEdit},
    };

    use std::collections::HashMap;

    impl ConfigurableUi for BsdfConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut new_config_tuple = None;

            // ui.set_width(ui.available_width());
            ui.vertical_centered_justified(|ui| {
                let bsdf_initial_type;
                match self {
                    BsdfConfig::Dielectric(config) => {
                        bsdf_initial_type = BsdfType::Dielectric;
                        egui::CollapsingHeader::new("Dielectric")
                            .default_open(true)
                            .id_source(config.id())
                            .show(ui, |ui| {
                                if config.configurable_ui(ui, ctx, scene_edits) {
                                    new_config_tuple =
                                        Some((BsdfConfig::Dielectric(config.clone()), config.id()));
                                }
                            });
                    }
                    BsdfConfig::RoughDielectric(config) => {
                        bsdf_initial_type = BsdfType::RoughDielectric;
                        egui::CollapsingHeader::new("Rough Dielectric")
                            .default_open(true)
                            .id_source(config.id())
                            .show(ui, |ui| {
                                if config.configurable_ui(ui, ctx, scene_edits) {
                                    new_config_tuple = Some((
                                        BsdfConfig::RoughDielectric(config.clone()),
                                        config.id(),
                                    ));
                                }
                            });
                    }
                    BsdfConfig::Diffuse(config) => {
                        bsdf_initial_type = BsdfType::Diffuse;
                        egui::CollapsingHeader::new("Diffuse")
                            .default_open(true)
                            .id_source(config.id())
                            .show(ui, |ui| {
                                if config.configurable_ui(ui, ctx, scene_edits) {
                                    new_config_tuple =
                                        Some((BsdfConfig::Diffuse(config.clone()), config.id()));
                                }
                            });
                    }
                    BsdfConfig::RoughPlastic(config) => {
                        bsdf_initial_type = BsdfType::RoughPlastic;
                        egui::CollapsingHeader::new("Rough Plastic")
                            .default_open(true)
                            .id_source(config.id())
                            .show(ui, |ui| {
                                if config.configurable_ui(ui, ctx, scene_edits) {
                                    new_config_tuple = Some((
                                        BsdfConfig::RoughPlastic(config.clone()),
                                        config.id(),
                                    ));
                                }
                            });
                    }
                    BsdfConfig::Conductor(config) => {
                        bsdf_initial_type = BsdfType::Conductor;
                        egui::CollapsingHeader::new("Conductor")
                            .default_open(true)
                            .id_source(config.id())
                            .show(ui, |ui| {
                                if config.configurable_ui(ui, ctx, scene_edits) {
                                    new_config_tuple =
                                        Some((BsdfConfig::Conductor(config.clone()), config.id()));
                                }
                            });
                    }
                    BsdfConfig::RoughConductor(config) => {
                        bsdf_initial_type = BsdfType::RoughConductor;
                        egui::CollapsingHeader::new("Rough Conductor")
                            .default_open(true)
                            .id_source(config.id())
                            .show(ui, |ui| {
                                if config.configurable_ui(ui, ctx, scene_edits) {
                                    new_config_tuple = Some((
                                        BsdfConfig::RoughConductor(config.clone()),
                                        config.id(),
                                    ));
                                }
                            });
                    }
                    BsdfConfig::Null(_config) => {
                        bsdf_initial_type = BsdfType::Null;
                        ui.label("Null Not Implemented");
                    }
                    BsdfConfig::BumpMap(_config) => {
                        bsdf_initial_type = BsdfType::BumpMap;
                        ui.label("BumpMap Not Implemented");
                    }
                    BsdfConfig::NormalMap(_config) => {
                        bsdf_initial_type = BsdfType::NormalMap;
                        ui.label("NormalMap Not Implemented");
                    }
                    BsdfConfig::DoubleSided(_config) => {
                        bsdf_initial_type = BsdfType::DoubleSided;
                        ui.label("DoubleSided Not Implemented");
                    }
                    BsdfConfig::Sellmeier(_config) => {
                        bsdf_initial_type = BsdfType::Sellmeier;
                        ui.label("Sellmeier Not Implemented");
                    }
                };

                let mut bsdf_replace = bsdf_initial_type.clone();

                egui::ComboBox::from_id_source(format!("combobox : {:?}", self.id()))
                    .selected_text("Replace BSDF")
                    .width(130.0)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut bsdf_replace, BsdfType::Diffuse, "Diffuse");
                        ui.selectable_value(&mut bsdf_replace, BsdfType::Dielectric, "Dielectric");
                        ui.selectable_value(
                            &mut bsdf_replace,
                            BsdfType::RoughDielectric,
                            "Rough Dielectric",
                        );
                        ui.selectable_value(
                            &mut bsdf_replace,
                            BsdfType::RoughPlastic,
                            "Rough Plastic",
                        );
                        ui.selectable_value(&mut bsdf_replace, BsdfType::Conductor, "Conductor");
                        ui.selectable_value(
                            &mut bsdf_replace,
                            BsdfType::RoughConductor,
                            "Rough Conductor",
                        );
                        ui.selectable_value(&mut bsdf_replace, BsdfType::Null, "Null");
                        ui.selectable_value(&mut bsdf_replace, BsdfType::BumpMap, "Bump Map");
                        ui.selectable_value(&mut bsdf_replace, BsdfType::NormalMap, "Normal Map");
                        ui.selectable_value(
                            &mut bsdf_replace,
                            BsdfType::DoubleSided,
                            "Double Sided",
                        );
                        ui.selectable_value(&mut bsdf_replace, BsdfType::Sellmeier, "Sellmeier");
                    });

                if bsdf_replace != bsdf_initial_type {
                    let new_default_bsdf = match bsdf_replace {
                        BsdfType::Diffuse => BsdfConfig::Diffuse(DiffuseConfig::default()),
                        BsdfType::Dielectric => BsdfConfig::Dielectric(DielectricConfig::default()),
                        BsdfType::RoughDielectric => {
                            BsdfConfig::RoughDielectric(RoughDielectricConfig::default())
                        }
                        BsdfType::RoughPlastic => {
                            BsdfConfig::RoughPlastic(RoughPlasticConfig::default())
                        }
                        BsdfType::Conductor => BsdfConfig::Conductor(ConductorConfig::default()),
                        BsdfType::RoughConductor => {
                            BsdfConfig::RoughConductor(RoughConductorConfig::default())
                        }
                        BsdfType::Null => BsdfConfig::Null(NullConfig::default()),
                        BsdfType::BumpMap => BsdfConfig::BumpMap(BumpMapConfig::default()),
                        BsdfType::NormalMap => BsdfConfig::NormalMap(NormalMapConfig::default()),
                        BsdfType::DoubleSided => {
                            BsdfConfig::DoubleSided(DoubleSidedConfig::default())
                        }
                        BsdfType::Sellmeier => BsdfConfig::Sellmeier(SellmeierConfig::default()),
                    };
                    new_config_tuple = Some((new_default_bsdf.clone(), self.id()));
                    *self = new_default_bsdf;
                }
            });

            if let Some((new_config, config_id)) = new_config_tuple {
                scene_edits.insert(
                    config_id,
                    Box::new(move |scene: &mut Scene, id: TnkiConfigId| {
                        if let Err(message) = scene.replace_bsdf(id, new_config) {
                            error!("{}", message);
                        }
                    }),
                );
            }
            false
        }
    }
}
