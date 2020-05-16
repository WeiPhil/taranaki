pub mod diffuse;
pub mod mirror;

use super::*;
use hittable::HitRecord;
use ray::*;

pub trait Bsdf {
    // Returns the scattered ray on this material if any with the attenuation
    fn scatter(&self, ray: &Ray, rec: &HitRecord, sample: Point2f) -> (Option<Ray>, Color3f);
}
