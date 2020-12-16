pub mod dielectric;
pub mod diffuse;
pub mod null;
pub mod roughmirror;

pub use self::{dielectric::*, diffuse::*, null::*, roughmirror::*};
use crate::phases::PhaseFunction;

use super::shapes::ItsRecord;
use crate::gen_enum_config;
use crate::phases::PhaseFunctionConfig;
use crate::utils::{vector::*, Float};
use std::fmt::Display;

/// A generic Bsdf enum to store concrete types that implement the BsdfPlugin trait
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

// TODO change to From trait
impl<'its> BsdfRecord<'its> {
    /// Create a new BsdfRecord with an unitialized outgoing direction from an intersection record
    pub fn from(its: &'its ItsRecord) -> BsdfRecord<'its> {
        BsdfRecord {
            its,
            wi: its.wi,
            wo: None,
        }
    }
}

pub trait BsdfPlugin {
    /// Samples a direction from the BSDF and returns a BSDFRecord and eval/pdf * cos(theta)
    fn sample(&self, bsdf_rec: &mut BsdfRecord, sample: Vector2f) -> Color3f;

    /// Evaluates a given set of incoming and outgoing direction for the BSDF (no cos(theta) weighting)
    fn eval(&self, bsdf_rec: &BsdfRecord) -> Color3f;

    /// Returns the probability distribution function value for the sampled outgoing direction
    fn pdf(&self, bsdf_rec: &BsdfRecord) -> Float;

    /// Samples a direction from the BSDF and returns the pdf as a byproduct, usefull when using multiple importance sampling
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

// impl From<BsdfConfig> for Bsdf {
//     fn from(bsdf_config: BsdfConfig) -> Self {
//         match bsdf_config {
//             BsdfConfig::Dielectric(bsdf_config) => Bsdf::Dielectric(Dielectric::from(bsdf_config)),
//             BsdfConfig::Diffuse(bsdf_config) => Bsdf::Diffuse(Diffuse::from(bsdf_config)),
//             BsdfConfig::RoughMirror(bsdf_config) => {
//                 Bsdf::RoughMirror(RoughMirror::from(bsdf_config))
//             }
//             BsdfConfig::PhaseFunction(phase_config) => match phase_config {
//                 PhaseFunctionConfig::Isotropic(isotropic_config) => {
//                     Bsdf::PhaseFunction(Isotropic::from(isotropic_config))
//                 }
//             },
//             BsdfConfig::Null(bsdf_config) => Bsdf::Null(Null::from(bsdf_config)),
//         }
//     }
// }

impl BsdfPlugin for Bsdf {
    fn sample(&self, bsdf_rec: &mut BsdfRecord, sample: Vector2f) -> Color3f {
        match self {
            Bsdf::Dielectric(bsdf) => bsdf.sample(bsdf_rec, sample),
            Bsdf::Diffuse(bsdf) => bsdf.sample(bsdf_rec, sample),
            Bsdf::RoughMirror(bsdf) => bsdf.sample(bsdf_rec, sample),
            Bsdf::PhaseFunction(phase) => match phase {
                PhaseFunction::Isotropic(bsdf) => bsdf.sample(bsdf_rec, sample),
            },
            Bsdf::Null(bsdf) => bsdf.sample(bsdf_rec, sample),
        }
    }

    fn sample_and_pdf(&self, bsdf_rec: &mut BsdfRecord, sample: Vector2f) -> (Color3f, Float) {
        match self {
            Bsdf::Dielectric(bsdf) => bsdf.sample_and_pdf(bsdf_rec, sample),
            Bsdf::Diffuse(bsdf) => bsdf.sample_and_pdf(bsdf_rec, sample),
            Bsdf::RoughMirror(bsdf) => bsdf.sample_and_pdf(bsdf_rec, sample),
            Bsdf::PhaseFunction(phase) => match phase {
                PhaseFunction::Isotropic(bsdf) => bsdf.sample_and_pdf(bsdf_rec, sample),
            },
            Bsdf::Null(bsdf) => bsdf.sample_and_pdf(bsdf_rec, sample),
        }
    }

    fn eval(&self, bsdf_rec: &BsdfRecord) -> Color3f {
        match self {
            Bsdf::Dielectric(bsdf) => bsdf.eval(bsdf_rec),
            Bsdf::Diffuse(bsdf) => bsdf.eval(bsdf_rec),
            Bsdf::RoughMirror(bsdf) => bsdf.eval(bsdf_rec),
            Bsdf::PhaseFunction(phase) => match phase {
                PhaseFunction::Isotropic(bsdf) => bsdf.eval(bsdf_rec),
            },
            Bsdf::Null(bsdf) => bsdf.eval(bsdf_rec),
        }
    }

    fn pdf(&self, bsdf_rec: &BsdfRecord) -> Float {
        match self {
            Bsdf::Dielectric(bsdf) => bsdf.pdf(bsdf_rec),
            Bsdf::Diffuse(bsdf) => bsdf.pdf(bsdf_rec),
            Bsdf::RoughMirror(bsdf) => bsdf.pdf(bsdf_rec),
            Bsdf::PhaseFunction(phase) => match phase {
                PhaseFunction::Isotropic(bsdf) => bsdf.pdf(bsdf_rec),
            },
            Bsdf::Null(bsdf) => bsdf.pdf(bsdf_rec),
        }
    }
}
