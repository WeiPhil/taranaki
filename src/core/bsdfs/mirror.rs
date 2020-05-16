use super::{Bsdf, Color3f};
use crate::core::{hittable::HitRecord, ray::Ray, reflect, Point2f};

pub struct Mirror {
    albedo: Color3f,
}

impl Mirror {
    pub fn new(albedo: Color3f) -> Mirror {
        Mirror { albedo }
    }
}

impl Bsdf for Mirror {
    // A simple labertian surface
    fn scatter(&self, ray: &Ray, rec: &HitRecord, _sample: Point2f) -> (Option<Ray>, Color3f) {
        let scatter_direction = reflect(ray.dir(), rec.n());
        let scattered = Ray::new(rec.p().clone(), scatter_direction);
        if scattered.dir().dot(rec.n()) > 0.0 {
            (Some(scattered), self.albedo.clone())
        } else {
            (None, self.albedo.clone())
        }
    }
}
