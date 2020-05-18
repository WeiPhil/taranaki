pub mod dielectric;
pub mod diffuse;
pub mod roughmirror;

pub use dielectric::Dielectric;
pub use diffuse::Diffuse;
pub use roughmirror::RoughMirror;

use super::{hittable::HitRecord, ray::Ray};
use crate::utils::vector::*;

pub trait Bsdf {
    // Returns the scattered ray on this material if any with the attenuation
    fn scatter(&self, ray: &Ray, rec: &HitRecord, sample: Point2f) -> (Option<Ray>, Color3f);
}
