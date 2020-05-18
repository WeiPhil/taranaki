use super::Bsdf;
use crate::{
    core::{hittable::HitRecord, ray::Ray},
    utils::{vector::*, warp},
};

pub struct Diffuse {
    albedo: Color3f,
}

impl Diffuse {
    pub fn new(albedo: Color3f) -> Diffuse {
        Diffuse { albedo }
    }
}

impl Bsdf for Diffuse {
    // A simple labertian surface
    fn scatter(&self, _ray: &Ray, rec: &HitRecord, sample: Point2f) -> (Option<Ray>, Color3f) {
        let scatter_direction = rec.n() + warp::square_to_random_unit_vector(sample);
        let scattered = Ray::new(rec.p().clone(), scatter_direction);
        (Some(scattered), self.albedo.clone())
    }
}
