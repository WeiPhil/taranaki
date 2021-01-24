pub mod dielectric;
pub mod diffuse;
pub mod null;
pub mod roughmirror;

pub use self::{dielectric::*, diffuse::*, null::*, roughmirror::*};

use crate::{
    gen_enum_config,
    phases::{PhaseFunction, PhaseFunctionConfig},
    records::ItsRecord,
    utils::{vector::*, Float},
};
use std::fmt::Debug;

/// A generic Bsdf enum to store concrete types that implement the BsdfPlugin trait
#[enum_dispatch(BsdfPlugin)]
#[derive(Debug)]
pub enum Bsdf {
    Dielectric(Dielectric),
    Diffuse(Diffuse),
    RoughMirror(RoughMirror),
    PhaseFunction(PhaseFunction),
    Null(Null),
}

gen_enum_config!(BsdfConfig for Bsdf, {
    Dielectric as "dielectric" : DielectricConfig,
    Diffuse as "diffuse" : DiffuseConfig,
    RoughMirror as "roughmirror" : RoughMirrorConfig,
    PhaseFunction as "phase" : PhaseFunctionConfig,
    Null as "null" : NullConfig,
});

pub struct BsdfRecord<'its> {
    /// Reference to the intersection record
    pub its: &'its ItsRecord<'its>,

    /// Incident direction in local coordinates
    pub wi: Vector3f,

    /// Outgoing sampled direction in local coordinates
    pub wo: Option<Vector3f>,
}

impl<'its> BsdfRecord<'its> {
    /// Create a new BsdfRecord with an unitialized outgoing direction from an intersection record
    pub fn from_its(its: &'its ItsRecord) -> BsdfRecord<'its> {
        BsdfRecord {
            its,
            wi: its.wi,
            wo: None,
        }
    }

    /// Fills the record with the specified outgoing direction
    pub fn with_wo(mut self, wo: Vector3f) -> Self {
        self.wo = Some(wo);
        self
    }
}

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
}
