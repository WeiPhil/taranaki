use super::Bsdf;
use crate::{
    core::{common::reflect, hittable::HitRecord, ray::Ray},
    utils::{vector::*, warp, Float},
};

pub struct RoughMirror {
    albedo: Color3f,
    fuzziness: Float,
}

impl RoughMirror {
    pub fn new(albedo: Color3f, fuzziness: Float) -> RoughMirror {
        RoughMirror { albedo, fuzziness }
    }
}

impl Bsdf for RoughMirror {
    // A simple labertian surface
    fn scatter(&self, ray: &Ray, rec: &HitRecord, sample: Point2f) -> (Option<Ray>, Color3f) {
        let scatter_direction = reflect(ray.dir(), rec.n());
        let scattered = Ray::new(
            rec.p().clone(),
            scatter_direction + self.fuzziness * warp::square_to_uniform_sphere(sample),
        );
        if scattered.dir().dot(rec.n()) > 0.0 {
            (Some(scattered), self.albedo.clone())
        } else {
            (None, self.albedo.clone())
        }
    }
}
