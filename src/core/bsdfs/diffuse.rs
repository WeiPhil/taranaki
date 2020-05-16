use super::{Bsdf, Color3f};
use crate::core::{hittable::HitRecord, ray::Ray, warp, Point2f};

pub struct Lambertian {
    albedo: Color3f,
}

impl Lambertian {
    pub fn new(albedo: Color3f) -> Lambertian {
        Lambertian { albedo }
    }
}

impl Bsdf for Lambertian {
    // A simple labertian surface
    fn scatter(&self, _ray: &Ray, rec: &HitRecord, sample: Point2f) -> (Option<Ray>, Color3f) {
        let scatter_direction = rec.n() + warp::square_to_random_unit_vector(sample);
        let scattered = Ray::new(rec.p().clone(), scatter_direction);
        (Some(scattered), self.albedo.clone())
    }
}
