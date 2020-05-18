#![allow(dead_code)]

use super::{random::PCG32, PI};
use crate::utils::vector::*;

pub fn square_to_random_unit_vector(sample: Point2f) -> Vector3f {
    let a = 2.0 * PI * sample[0];
    let z = 2.0 * sample[1] - 1.0;
    let r = (1.0 - z * z).sqrt();
    Vector3f::new(r * a.cos(), r * a.sin(), z)
}

pub fn square_to_cosine_hemisphere(sample: Point2f) -> Vector3f {
    let phi = sample[1] * 2.0 * PI;
    let sin_theta = (sample[0]).sqrt();
    let cos_theta = (1.0 - sample[0]).sqrt();
    let (sin_phi, cos_phi) = phi.sin_cos();
    Vector3f::new(sin_theta * cos_phi, sin_theta * sin_phi, cos_theta)
}

pub fn square_to_uniform_sphere(sample: Point2f) -> Vector3f {
    let z = 2.0 * sample[0] - 1.0;
    let r = (1.0 - (z * z)).sqrt();
    let phi = 2.0 * PI * sample[1];
    let (sin_phi, cos_phi) = phi.sin_cos();
    Vector3f::new(r * cos_phi, r * sin_phi, z)
}

pub fn square_to_uniform_disk(sample: Point2f) -> Point2f {
    let r = (sample[0]).sqrt();
    let theta = 2.0 * PI * sample[1];
    let (sin_theta, cos_theta) = theta.sin_cos();
    return Point2f::new(r * sin_theta, r * cos_theta);
}

pub fn random_in_unit_sphere(rng: &mut PCG32) -> Vector3f {
    loop {
        let p = 2.0 * rng.next::<Vector3f>() - Vector3f::new(1.0, 1.0, 1.0);
        if p.norm_squared() >= 1.0 {
            continue;
        }
        return p;
    }
}
