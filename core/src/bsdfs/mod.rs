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

#[cfg(feature = "gui")]
use crate::{
    base::configparsing::ConfigurableUi,
    scene::{Scene, SceneEdit},
};

#[cfg(feature = "gui")]
use std::collections::HashMap;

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
impl ConfigurableUi for BsdfConfig {
    fn configurable_ui(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::CtxRef,
        scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
    ) -> bool {
        // ui.vertical_centered_justified(|ui| {
        //     if ui.button("Replace").clicked() {
        //         egui::Window::new("Choose a Bsdf").show(ctx, |ui| {
        //             let mut selected = 0;
        //             egui::ComboBox::from_label("Select a Bsdf").show_ui(ui, |ui| {
        //                 ui.selectable_value(&mut selected, 0, "Dielectric");
        //                 ui.selectable_value(&mut selected, 1, "RoughDielectric");
        //                 ui.selectable_value(&mut selected, 2, "Diffuse");
        //             });
        //         });
        //     }
        // });
        let mut config_tuple = None;
        match self {
            BsdfConfig::Dielectric(_config) => {
                ui.label("Dielectric Not Implemented");
            }
            BsdfConfig::RoughDielectric(_config) => {
                ui.label("RoughDielectric Not Implemented");
            }
            BsdfConfig::Diffuse(_config) => {
                ui.label("Diffuse Not Implemented");
            }
            BsdfConfig::RoughPlastic(config) => {
                if config.configurable_ui(ui, ctx, scene_edits) {
                    config_tuple = Some((BsdfConfig::RoughPlastic(config.clone()), config.id()));
                }
            }
            BsdfConfig::Conductor(_config) => {
                ui.label("Conductor Not Implemented");
            }
            BsdfConfig::RoughConductor(_config) => {
                ui.label("RoughConductor Not Implemented");
            }
            BsdfConfig::Null(_config) => {
                ui.label("Null Not Implemented");
            }
            BsdfConfig::BumpMap(_config) => {
                ui.label("BumpMap Not Implemented");
            }
            BsdfConfig::NormalMap(_config) => {
                ui.label("NormalMap Not Implemented");
            }
            BsdfConfig::DoubleSided(_config) => {
                ui.label("DoubleSided Not Implemented");
            }
            BsdfConfig::Sellmeier(_config) => {
                ui.label("Sellmeier Not Implemented");
            }
        };
        if let Some((new_config, config_id)) = config_tuple {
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
