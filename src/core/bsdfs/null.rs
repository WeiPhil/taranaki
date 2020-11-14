use super::BsdfPlugin;
use crate::{
    core::{hittable::HitRecord, ray::Ray},
    utils::vector::*,
};
use std::fmt::Display;

/// A null BSDF which acts as noop on the incoming ray.
/// This can be usefull in some situations where boundaries have no interaction effect
#[derive(Debug)]
pub struct Null;

impl BsdfPlugin for Null {
    // A noop scatter event
    fn scatter(&self, ray: &Ray, _rec: &HitRecord, _sample: Point2f) -> (Option<Ray>, Color3f) {
        (Some(*ray), Color3f::new(1.0, 1.0, 1.0))
    }
}

/// Printing Null
impl Display for Null {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "Null []")
    }
}
