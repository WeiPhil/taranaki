#![allow(dead_code)]

use super::{frame::Frame, Float, INV_2PI, INV_4PI, INV_PI, PI};
use crate::base::vector::*;

/// Returns the cartesian coordinates corresponding to theta, phi and r in spherical coordinates
pub fn cartesian_from_spherical(theta: Float, phi: Float, r: Float) -> Vector3f {
    let (sin_theta, cos_theta) = theta.sin_cos();
    let (sin_phi, cos_phi) = phi.sin_cos();
    Vector3f::new(
        r * sin_theta * cos_phi,
        r * sin_theta * sin_phi,
        r * cos_theta,
    )
}

pub fn square_to_random_unit_vector(sample: Vector2f) -> Vector3f {
    let a = 2.0 * PI * sample[0];
    let z = 2.0 * sample[1] - 1.0;
    let r = (1.0 - z * z).sqrt();
    Vector3f::new(r * a.cos(), r * a.sin(), z)
}

pub fn square_to_cosine_hemisphere(sample: Vector2f) -> Vector3f {
    let phi = sample[1] * 2.0 * PI;
    let sin_theta = (sample[0]).sqrt();
    let cos_theta = (1.0 - sample[0]).sqrt();
    let (sin_phi, cos_phi) = phi.sin_cos();
    Vector3f::new(sin_theta * cos_phi, sin_theta * sin_phi, cos_theta)
}

pub fn square_to_cosine_hemisphere_pdf(v: &Vector3f) -> Float {
    Frame::cos_theta(v) * INV_PI
}

pub fn square_to_uniform_sphere(sample: Vector2f) -> Vector3f {
    let z = 2.0 * sample[0] - 1.0;
    let r = (1.0 - (z * z)).sqrt();
    let phi = 2.0 * PI * sample[1];
    let (sin_phi, cos_phi) = phi.sin_cos();
    Vector3f::new(r * cos_phi, r * sin_phi, z)
}

pub fn square_to_uniform_sphere_pdf() -> Float {
    INV_4PI
}

pub fn square_to_uniform_hemisphere_pdf(v: &Vector3f) -> Float {
    if Frame::cos_theta(v) < 0.0 {
        0.0
    } else {
        INV_2PI
    }
}

pub fn square_to_uniform_hemisphere(sample: Vector2f) -> Vector3f {
    let z = 2.0 * sample.x - 1.0;
    let r = (1.0 - (z * z)).sqrt();
    let phi = PI * sample.y;
    let (sin_phi, cos_phi) = phi.sin_cos();
    let x = r * sin_phi;
    let y = r * cos_phi;
    let result = Vector3f::new(x, y, z);
    if result.dot(&Normal3f::new(0.0, 0.0, 1.0)) < 0.0 {
        -result
    } else {
        result
    }
}

pub fn square_to_uniform_disk(sample: Vector2f) -> Vector2f {
    let r = (sample[0]).sqrt();
    let theta = 2.0 * PI * sample[1];
    let (sin_theta, cos_theta) = theta.sin_cos();
    Vector2f::new(r * cos_theta, r * sin_theta)
}

/// Linear interpolation between start and end given a fraction
pub fn lerp_1d(frac: Float, start: Float, end: Float) -> Float {
    (start * (1.0 - frac)) + (end * frac)
}
