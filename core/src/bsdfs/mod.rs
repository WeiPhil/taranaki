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
        configparsing::{ConfigStruct, TnkiConfigId},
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

impl ConfigStruct for BsdfConfig {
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
