pub mod dielectric;
pub mod diffuse;
pub mod null;
pub mod roughmirror;

pub use dielectric::Dielectric;
pub use diffuse::Diffuse;
pub use null::Null;
pub use roughmirror::RoughMirror;

use super::{hittable::HitRecord, phases::PhaseFunction, ray::Ray};
use crate::utils::vector::*;
use std::fmt::Display;

#[derive(Debug)]
pub enum Bsdf {
    Dielectric(Dielectric),
    Diffuse(Diffuse),
    RoughMirror(RoughMirror),
    PhaseFunction(PhaseFunction),
    Null(Null),
}

pub trait BsdfPlugin {
    // Returns the scattered ray on this material if any with the attenuation
    fn scatter(&self, ray: &Ray, rec: &HitRecord, sample: Point2f) -> (Option<Ray>, Color3f);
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
    fn scatter(&self, ray: &Ray, rec: &HitRecord, sample: Point2f) -> (Option<Ray>, Color3f) {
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
