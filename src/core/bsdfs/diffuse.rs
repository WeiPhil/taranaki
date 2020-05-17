use super::{Bsdf, Color3f};
use crate::core::{hittable::HitRecord, ray::Ray, warp, Float};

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
    fn scatter(
        &self,
        _ray: &Ray,
        rec: &HitRecord,
        sample: (Float, Float),
    ) -> (Option<Ray>, Color3f) {
        let scatter_direction = rec.n() + warp::square_to_random_unit_vector(sample);
        let scattered = Ray::new(rec.p().clone(), scatter_direction);
        (Some(scattered), self.albedo.clone())
    }
}
