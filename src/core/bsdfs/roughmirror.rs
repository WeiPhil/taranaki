use super::{Bsdf, Color3f};
use crate::core::{hittable::HitRecord, ray::Ray, vector::reflect, warp, Float};

pub struct RoughMirror {
    albedo: Color3f,
    fuzziness: Float,
}

impl RoughMirror {
    pub fn new(albedo: Color3f, fuzziness: Float) -> RoughMirror {
        RoughMirror { albedo, fuzziness }
    }

    pub fn mirror(albedo: Color3f) -> RoughMirror {
        RoughMirror {
            albedo,
            fuzziness: 0.0,
        }
    }
}

impl Bsdf for RoughMirror {
    // A simple labertian surface
    fn scatter(
        &self,
        ray: &Ray,
        rec: &HitRecord,
        sample: (Float, Float),
    ) -> (Option<Ray>, Color3f) {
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
