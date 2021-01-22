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
use std::fmt::Display;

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

impl<'its> From<&'its ItsRecord<'its>> for BsdfRecord<'its> {
    /// Create a new BsdfRecord with an unitialized outgoing direction from an intersection record
    fn from(its: &'its ItsRecord) -> BsdfRecord<'its> {
        BsdfRecord {
            its,
            wi: its.wi,
            wo: None,
        }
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

impl Display for Bsdf {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "{}",
            match self {
                Bsdf::Dielectric(bsdf) => bsdf.to_string(),
                Bsdf::Diffuse(bsdf) => bsdf.to_string(),
                Bsdf::RoughMirror(bsdf) => bsdf.to_string(),
                Bsdf::PhaseFunction(phase) => match phase {
                    PhaseFunction::Isotropic(bsdf) => bsdf.to_string(),
                },
                Bsdf::Null(bsdf) => bsdf.to_string(),
            }
        )
    }
}
