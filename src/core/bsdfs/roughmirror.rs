use super::BsdfPlugin;
use crate::{
    core::{common::reflect, hittable::HitRecord, ray::Ray},
    utils::{vector::*, warp, Float},
};
use std::fmt::Display;

#[derive(Debug)]
pub struct RoughMirror {
    albedo: Color3f,
    fuzziness: Float,
}

impl RoughMirror {
    pub fn new(albedo: Color3f, fuzziness: Float) -> RoughMirror {
        RoughMirror { albedo, fuzziness }
    }
}

impl BsdfPlugin for RoughMirror {
    // A simple labertian surface
    fn scatter(&self, ray: &Ray, rec: &HitRecord, sample: Point2f) -> (Option<Ray>, Color3f) {
        let scatter_direction = reflect(ray.dir(), &rec.n);
        let scattered = Ray::new(
            rec.p,
            scatter_direction + self.fuzziness * warp::square_to_uniform_sphere(sample),
            ray.time(),
        );
        if scattered.dir().dot(&rec.n) > 0.0 {
            (Some(scattered), self.albedo.clone())
        } else {
            (None, self.albedo.clone())
        }
    }
}

/// Printing RoughMirror
impl Display for RoughMirror {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "RoughMirror [ albedo = {:?}
            fuzziness = {} ]",
            self.albedo.as_slice(),
            self.fuzziness,
        )
    }
}
