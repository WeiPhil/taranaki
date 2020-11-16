pub mod dielectric;
pub mod diffuse;
pub mod null;
pub mod roughmirror;

pub use self::{dielectric::Dielectric, diffuse::Diffuse, null::Null, roughmirror::RoughMirror};

use super::{phases::PhaseFunction, ray::Ray, shapes::ItsRecord};
use crate::utils::vector::*;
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

// pub enum BsdfRecord{

// }

pub trait BsdfPlugin {
    // Returns the scattered ray on this material if any with the attenuation
    fn scatter(&self, ray: &Ray, rec: &ItsRecord, sample: Point2f) -> (Option<Ray>, Color3f);

    // / Samples a direction from the BSDF and returns eval/pdf * cos(theta)
    // fn sample(&self, bsdf_rec: &mut BsdfRecord, sample: Point2f) -> Color3f;

    // /// Evaluates a given set of incoming and outgoing direction for the BSDF (no cos(theta) weighting)
    // fn eval(&self, bsdf_rec: &BsdfRecord) -> (Option<Ray>, Color3f);

    // /// Returns the probability of sampling a given direction set of direction
    // fn pdf(&self, bsdf_rec: &ItsRecord) -> (Option<Ray>, Color3f);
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

impl BsdfPlugin for Bsdf {
    #[inline(always)]
    fn scatter(&self, ray: &Ray, rec: &ItsRecord, sample: Point2f) -> (Option<Ray>, Color3f) {
        match self {
            Bsdf::Dielectric(bsdf) => bsdf.scatter(ray, rec, sample),
            Bsdf::Diffuse(bsdf) => bsdf.scatter(ray, rec, sample),
            Bsdf::RoughMirror(bsdf) => bsdf.scatter(ray, rec, sample),
            Bsdf::PhaseFunction(phase) => match phase {
                PhaseFunction::Isotropic(bsdf) => bsdf.scatter(ray, rec, sample),
            },
            Bsdf::Null(bsdf) => bsdf.scatter(ray, rec, sample),
        }
    }
}
