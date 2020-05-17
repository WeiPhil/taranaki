use super::vector::{Color3f, Point2f};
use super::{schlick, Bsdf};
use crate::core::{
    hittable::HitRecord,
    ray::Ray,
    vector::{reflect, refract},
};
use crate::Float;
use num::Float as math;

pub struct Dielectric {
    eta: Float,
    inv_eta: Float,
}

impl Dielectric {
    pub fn new(eta: Float) -> Dielectric {
        Dielectric {
            eta,
            inv_eta: 1.0 / eta,
        }
    }

    pub fn inv_eta(&self) -> Float {
        self.inv_eta
    }

    pub fn eta(&self) -> Float {
        self.eta
    }
}

impl Bsdf for Dielectric {
    // A simple labertian surface
    fn scatter(&self, ray: &Ray, rec: &HitRecord, sample: Point2f) -> (Option<Ray>, Color3f) {
        // vacuum / material or material / vacuum
        let eta = if rec.front_face() {
            self.inv_eta
        } else {
            self.eta
        };

        let normed_ray = ray.dir().normalize();

        let cos_theta = math::min((-normed_ray).dot(rec.n()), 1.0);
        let sin_theta = math::sqrt(1.0 - cos_theta * cos_theta);

        // handle total internal reflection
        if eta * sin_theta > 1.0 {
            let reflected = reflect(&normed_ray, rec.n());
            return (
                Some(Ray::new(rec.p().clone(), reflected)),
                Color3f::new(1.0, 1.0, 1.0),
            );
        }

        // Ray can either be reflected or refracted, for sake of simplicity
        // we will use schlick's approximation of the fresnel equation
        let approx_fresnel = schlick(cos_theta, eta);

        if sample[0] < approx_fresnel {
            // println!("{} {} ", sample, approx_fresnel);
            let reflected = reflect(&normed_ray, rec.n());
            return (
                Some(Ray::new(rec.p().clone(), reflected)),
                Color3f::new(1.0, 1.0, 1.0),
            );
        }

        let refracted = refract(&normed_ray, rec.n(), eta);

        (
            Some(Ray::new(rec.p().clone(), refracted)),
            Color3f::new(1.0, 1.0, 1.0),
        )
    }
}
