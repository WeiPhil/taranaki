pub mod bumpmap;
pub mod conductor;
pub mod dielectric;
pub mod diffuse;
pub mod doublesided;
pub mod iridescent;
pub mod iridescentdielectric;
pub mod multiiridescent;
pub mod normalmap;
pub mod null;
pub mod roughconductor;
pub mod roughdielectric;
pub mod roughiridescent;
pub mod roughplastic;
pub mod sellmeier;

pub use self::{
    bumpmap::*, conductor::*, dielectric::*, diffuse::*, doublesided::*, iridescent::*,
    multiiridescent::*, normalmap::*, null::*, roughconductor::*, roughdielectric::*,
    roughiridescent::*, roughplastic::*, sellmeier::*,iridescentdielectric::*
};

use crate::{
    base::records::{BsdfLobe, BsdfRecord},
    base::{
        configparsing::{Configurable, TnkiConfigId},
        spectrum::{SpectralPdf, Spectrum},
    },
    gen_enum_config,
    samplers::Sampler,
};
use std::fmt::Debug;

/// A generic Bsdf enum to store concrete types that implement the BsdfInterface trait
#[enum_dispatch(BsdfInterface)]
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
    Iridescent(Iridescent),
    RoughIridescent(RoughIridescent),
    MultiIridescent(MultiIridescent),
    IridescentDielectric(IridescentDielectric),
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
    Iridescent as "iridescent" : IridescentConfig,
    RoughIridescent as "roughiridescent" : RoughIridescentConfig,
    MultiIridescent as "multiiridescent" : MultiIridescentConfig,
    IridescentDielectric as "iridescentdielectric" : IridescentDielectricConfig,
});

#[enum_dispatch]
pub trait BsdfInterface {
    /**     
     *  Samples a direction from a BSDF and returns fr/pdf * cos(theta).
     *  (fr : reflection function)
     */
    fn sample(&self, bsdf_rec: &mut BsdfRecord, sampler: &mut Sampler) -> Spectrum;

    /**     
     *  Evaluates a given set of incoming and outgoing direction for the BSDF
     *  and returns fr * cos(theta).
     */
    fn eval(&self, bsdf_rec: &BsdfRecord) -> Spectrum;

    /**     
     *  Returns the probability density function value for the sampled outgoing direction.
     */
    fn pdf(&self, bsdf_rec: &BsdfRecord) -> SpectralPdf;

    /**     
     *  Samples a direction from the BSDF and returns the pdf as a byproduct.
     *  This is usefull when doing multiple importance sampling
     */
    fn sample_and_pdf(
        &self,
        bsdf_rec: &mut BsdfRecord,
        sampler: &mut Sampler,
    ) -> (Spectrum, SpectralPdf);

    /**     
     *  Returns the samplable components of this BSDF, usefull e.g to avoid sampling the
     *  light hierarchy for dirac distributions or particular queries that only work on
     *  certain types of BSDFs
     */
    fn lobes(&self) -> BsdfLobe;

    /// Returns the unique id of the configuration used to create the bsdf
    fn config_id(&self) -> TnkiConfigId;
}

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
            BsdfConfig::Iridescent(config) => config.id(),
            BsdfConfig::RoughIridescent(config) => config.id(),
            BsdfConfig::MultiIridescent(config) => config.id(),
            BsdfConfig::IridescentDielectric(config) => config.id(),
        }
    }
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
        Iridescent,
        RoughIridescent,
        MultiIridescent,
        IridescentDielectric
    }

    use super::*;

    use crate::{
        base::configparsing::ui::ConfigurableUi,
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

            ui.set_width(ui.available_width());
            ui.vertical_centered_justified(|ui| {
                let bsdf_initial_type;

                macro_rules! bsdf_configurable_ui {
                    ($(($bsdfvariant:ident,$bsdfvariantconfig:ident,$bsdfname:expr)),+) => {
                        match self {
                            $(BsdfConfig::$bsdfvariant(config) => {
                                bsdf_initial_type = BsdfType::$bsdfvariant;
                                egui::CollapsingHeader::new($bsdfname)
                                    .default_open(true)
                                    .id_source(config.id())
                                    .show(ui, |ui| {
                                        if config.configurable_ui(ui, ctx, scene_edits) {
                                            new_config_tuple =
                                                Some((BsdfConfig::$bsdfvariant(config.clone()), config.id()));
                                        }
                                    });
                            }),+
                        }

                        let mut bsdf_replace = bsdf_initial_type.clone();

                        egui::ComboBox::from_id_source(format!("combobox : {:?}", self.id()))
                            .selected_text("Replace BSDF")
                            .width(130.0)
                            .show_ui(ui, |ui| {
                                $(ui.selectable_value(&mut bsdf_replace, BsdfType::$bsdfvariant, $bsdfname);)+
                            });

                        if bsdf_replace != bsdf_initial_type {
                            let new_default_bsdf = match bsdf_replace {
                                $(BsdfType::$bsdfvariant => BsdfConfig::$bsdfvariant($bsdfvariantconfig::default())),+
                            };
                            new_config_tuple = Some((new_default_bsdf.clone(), self.id()));
                            *self = new_default_bsdf;
                        }
                    }
                }
                
                // This macro call handles any BSDF change in the gui
                // Make sure your BSDF is added to this list
                bsdf_configurable_ui!(
                    (Dielectric, DielectricConfig, "Dielectric"),
                    (RoughDielectric, RoughDielectricConfig, "Rough Dielectric"),
                    (Diffuse, DiffuseConfig, "Diffuse"),
                    (RoughPlastic, RoughPlasticConfig, "Rough Plastic"),
                    (Conductor, ConductorConfig , "Conductor"),
                    (RoughConductor, RoughConductorConfig, "Rough Conductor"),
                    (Null, NullConfig, "Null"),
                    (BumpMap, BumpMapConfig, "Bump Mapped"),
                    (NormalMap, NormalMapConfig, "Normal Mapped"),
                    (DoubleSided, DoubleSidedConfig, "Double Sided"),
                    (Sellmeier, SellmeierConfig, "Sellmeier"),
                    (Iridescent, IridescentConfig, "Iridescent"),
                    (RoughIridescent, RoughIridescentConfig, "Rough Iridescent"),
                    (MultiIridescent, MultiIridescentConfig, "Multi Iridescent"),
                    (IridescentDielectric, IridescentDielectricConfig, "Iridescent Dielectric")
                );
            });

            if let Some((new_config, config_id)) = new_config_tuple {
                scene_edits.insert(
                    config_id,
                    Box::new(move |scene: &mut Scene, id: TnkiConfigId| {
                        scene.replace_bsdf(id, new_config)
                    }),
                );
            }
            false
        }
    }
}
