pub mod dielectric;
pub mod diffuse;
pub mod roughmirror;

use super::*;
use crate::Float;
use hittable::HitRecord;
use ray::*;
use vector::{Color3f, Point2f};

pub trait Bsdf {
    // Returns the scattered ray on this material if any with the attenuation
    fn scatter(&self, ray: &Ray, rec: &HitRecord, sample: Point2f) -> (Option<Ray>, Color3f);
}

/// Schlick's approximation of the fresnel for dielectric
fn schlick(cos_theta: Float, eta: Float) -> Float {
    let r0 = (1.0 - eta) / (1.0 + eta);
    let r0 = r0 * r0;
    r0 + (1.0 - r0) * (1.0 - cos_theta).powi(5)
}
