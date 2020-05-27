use super::BsdfPlugin;
use crate::{
    core::{hittable::HitRecord, ray::Ray},
    utils::{vector::*, warp},
};
use std::fmt::Display;

/// A lambertian diffuse BSDF with a given reflectance albedo
pub struct Diffuse {
    albedo: Color3f,
}

impl Diffuse {
    /// Create a new diffuse BSDF with the given albedo
    pub fn new(albedo: Color3f) -> Diffuse {
        Diffuse { albedo }
    }
}

impl BsdfPlugin for Diffuse {
    /// A simple labertian surface
    fn scatter(&self, ray: &Ray, rec: &HitRecord, sample: Point2f) -> (Option<Ray>, Color3f) {
        let scatter_direction = rec.n + warp::square_to_random_unit_vector(sample);
        let scattered = Ray::new(rec.p, scatter_direction, ray.time());
        (Some(scattered), self.albedo.clone())
    }
}

/// Printing Diffuse
impl Display for Diffuse {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "Diffuse [ albedo = {:?} ]", self.albedo.as_slice())
    }
}
