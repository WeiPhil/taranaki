use super::BsdfPlugin;
use crate::{
    core::{common::*, ray::Ray, shapes::ItsRecord},
    utils::{vector::*, Float},
};
use std::fmt::Display;

#[derive(Debug)]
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
}

#[test]
fn test() {
    let vec = Vector3f::new(1.0, 0.0, 0.0);
    let vec2 = Vector3f::new(0.0, 0.0, 1.0);

    println!("{}", -(vec.dot(&vec2)));
    println!("{}", (-vec.dot(&vec2)));
    println!("{}", -vec.dot(&vec2));
}

impl BsdfPlugin for Dielectric {
    // A simple labertian surface
    fn scatter(&self, ray: &Ray, rec: &ItsRecord, sample: Point2f) -> (Option<Ray>, Color3f) {
        // vacuum / material or material / vacuum
        let eta = if ray.dir().dot(&rec.sh_frame.n) < 0.0 {
            self.inv_eta
        } else {
            self.eta
        };

        let n = rec.sh_frame.n;

        let normed_ray = ray.dir().normalize();

        let cos_theta = -normed_ray.dot(&n).min(1.0);
        let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();

        // handle total internal reflection
        if eta * sin_theta > 1.0 {
            let reflected = reflect(&normed_ray, &n);
            return (
                Some(Ray::new(rec.p, reflected, ray.time())),
                Color3f::new(1.0, 1.0, 1.0),
            );
        }

        // Ray can either be reflected or refracted, for sake of simplicity
        // we will use schlick's approximation of the fresnel equation
        let approx_fresnel = schlick(cos_theta, eta);

        if sample[0] < approx_fresnel {
            // println!("{} {} ", sample, approx_fresnel);
            let reflected = reflect(&normed_ray, &n);
            return (
                Some(Ray::new(rec.p, reflected, ray.time())),
                Color3f::new(1.0, 1.0, 1.0),
            );
        }

        let refracted = refract(&normed_ray, &n, eta);

        (
            Some(Ray::new(rec.p, refracted, ray.time())),
            Color3f::new(1.0, 1.0, 1.0),
        )
    }
}

/// Printing Dielectric
impl Display for Dielectric {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "Dielectric [ eta = {} ]", self.eta)
    }
}
