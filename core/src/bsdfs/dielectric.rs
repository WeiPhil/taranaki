use super::{BsdfPlugin, BsdfRecord};
use crate::gen_struct_config;
use crate::utils::{vector::*, Float};
use std::fmt::Debug;
pub struct Dielectric {
    eta: Float,
    inv_eta: Float,
}

gen_struct_config!(DielectricConfig for Dielectric, { eta : Float where "default_eta" = 1.5 });

impl Dielectric {
    pub fn new(config: DielectricConfig) -> Dielectric {
        Dielectric {
            eta: config.eta,
            inv_eta: 1.0 / config.eta,
        }
    }

    /// Refracts a direction in local coordinates given the transmitted cos(theta) and eta
    #[inline(always)]
    fn _refract(&self, w: &Vector3f, cos_theta_trans: Float) {
        let scaling = if cos_theta_trans < 0.0 {
            -self.inv_eta
        } else {
            -self.eta
        };
        Vector3f::new(scaling * w.x, scaling * w.y, cos_theta_trans);
    }
}

impl BsdfPlugin for Dielectric {
    // A simple labertian surface
    // fn scatter(&self, ray: &Ray, its: &ItsRecord, sample: Vector2f) -> (Option<Ray>, Color3f) {
    //     // vacuum / material or material / vacuum
    //     let eta = if ray.dir.dot(&its.sh_frame.n) < 0.0 {
    //         self.inv_eta
    //     } else {
    //         self.eta
    //     };

    //     let n = its.sh_frame.n;

    //     let normed_ray = ray.dir.normalize();

    //     let cos_theta = -normed_ray.dot(&n).min(1.0);
    //     let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();

    //     // handle total internal reflection
    //     if eta * sin_theta > 1.0 {
    //         let reflected = reflect(&normed_ray, &n);
    //         return (
    //             Some(Ray::new(its.p, reflected, ray.time)),
    //             Color3f::new(1.0, 1.0, 1.0),
    //         );
    //     }

    //     // Ray can either be reflected or refracted, for sake of simplicity
    //     // we will use schlick's approximation of the fresnel equation
    //     let approx_fresnel = schlick(cos_theta, eta);

    //     if sample[0] < approx_fresnel {
    //         // println!("{} {} ", sample, approx_fresnel);
    //         let reflected = reflect(&normed_ray, &n);
    //         return (
    //             Some(Ray::new(its.p, reflected, ray.time)),
    //             Color3f::new(1.0, 1.0, 1.0),
    //         );
    //     }

    //     let refracted = refract(&normed_ray, &n, eta);

    //     (
    //         Some(Ray::new(its.p, refracted, ray.time)),
    //         Color3f::new(1.0, 1.0, 1.0),
    //     )
    // }

    fn sample(&self, _bsdf_rec: &mut BsdfRecord, _sample: Vector2f) -> Color3f {
        todo!()
    }

    fn sample_and_pdf(&self, _bsdf_rec: &mut BsdfRecord, _sample: Vector2f) -> (Color3f, Float) {
        todo!()
    }

    fn eval(&self, _bsdf_rec: &BsdfRecord) -> Color3f {
        todo!()
    }

    fn pdf(&self, _bsdf_rec: &BsdfRecord) -> Float {
        todo!()
    }
}

/// Printing Dielectric
impl Debug for Dielectric {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "Dielectric [ eta = {:?} , inv_eta = {:?}]",
            self.eta, self.inv_eta
        )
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
