pub mod conductor;
pub mod dielectric;
pub mod diffuse;
pub mod diffuseglossy;
pub mod mirror;
pub mod null;
pub mod roughmirror;

pub use self::{
    conductor::*, dielectric::*, diffuse::*, diffuseglossy::*, mirror::*, null::*, roughmirror::*,
};

use crate::{
    gen_enum_config,
    phases::{PhaseFunction, PhaseFunctionConfig},
    records::{BsdfComponent, BsdfRecord},
    utils::{vector::*, Float},
};
use std::fmt::Debug;

/// A generic Bsdf enum to store concrete types that implement the BsdfPlugin trait
#[enum_dispatch(BsdfPlugin)]
#[derive(Debug)]
pub enum Bsdf {
    Dielectric(Dielectric),
    Mirror(Mirror),
    Conductor(Conductor),
    Diffuse(Diffuse),
    DiffuseGlossy(DiffuseGlossy),
    RoughMirror(RoughMirror),
    PhaseFunction(PhaseFunction),
    Null(Null),
}

gen_enum_config!(BsdfConfig for Bsdf, {
    Dielectric as "dielectric" : DielectricConfig,
    Conductor as "conductor" : ConductorConfig,
    Mirror as "mirror" : MirrorConfig,
    Diffuse as "diffuse" : DiffuseConfig,
    DiffuseGlossy as "diffuseglossy" : DiffuseGlossyConfig,
    RoughMirror as "roughmirror" : RoughMirrorConfig,
    PhaseFunction as "phase" : PhaseFunctionConfig,
    Null as "null" : NullConfig,
});

#[enum_dispatch]
pub trait BsdfPlugin {
    /**     
     *  Samples a direction from a BSDF and returns fr/pdf * cos(theta).
     *  (fr : reflection function)
     */
    fn sample(&self, bsdf_rec: &mut BsdfRecord, sample: Vector2f) -> Color3f;

    /**     
     *  Evaluates a given set of incoming and outgoing direction for the BSDF
     *  and returns fr * cos(theta).
     */
    fn eval(&self, bsdf_rec: &BsdfRecord) -> Color3f;

    /**     
     *  Returns the probability density function value for the sampled outgoing direction.
     */
    fn pdf(&self, bsdf_rec: &BsdfRecord) -> Float;

    /**     
     *  Samples a direction from the BSDF and returns the pdf as a byproduct.
     *  This is usefull when doing multiple importance sampling
     */
    fn sample_and_pdf(&self, bsdf_rec: &mut BsdfRecord, sample: Vector2f) -> (Color3f, Float);

    /**     
     *  Returns the samplable components of this BSDF, usefull e.g to avoid sampling the
     *  light hierarchy for dirac distributions or particular queries that only work on
     *  certain types of BSDFs
     */
    fn components(&self) -> BsdfComponent;
}
