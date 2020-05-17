use super::vector::Vector3f;
use super::*;
use num::Float as math;
use random::PCG32;

pub fn square_to_random_unit_vector(sample: (Float, Float)) -> Vector3f {
    let a = 2.0 * PI * sample.0;
    let z = 2.0 * sample.1 - 1.0;
    let r = math::sqrt(1.0 - z * z);
    Vector3f(r * math::cos(a), r * math::sin(a), z)
}

pub fn square_to_cosine_hemisphere(sample: (Float, Float)) -> Vector3f {
    let phi = sample.1 * 2.0 * PI;
    let sin_theta = math::sqrt(sample.0);
    let cos_theta = math::sqrt(1.0 - sample.0);
    let (sin_phi, cos_phi) = math::sin_cos(phi);
    Vector3f(sin_theta * cos_phi, sin_theta * sin_phi, cos_theta)
}

pub fn square_to_uniform_sphere(sample: (Float, Float)) -> Vector3f {
    let z = 2.0 * sample.0 - 1.0;
    let r = math::sqrt(1.0 - (z * z));
    let phi = 2.0 * PI * sample.1;
    let (sin_phi, cos_phi) = math::sin_cos(phi);
    Vector3f(r * cos_phi, r * sin_phi, z)
}

pub fn square_to_uniform_disk(sample: (Float, Float)) -> (Float, Float) {
    let r = math::sqrt(sample.0);
    let theta = 2.0 * PI * sample.1;
    let (sin_theta, cos_theta) = math::sin_cos(theta);
    return (r * sin_theta, r * cos_theta);
}

pub fn random_in_unit_sphere(rng: &mut PCG32) -> Vector3f {
    loop {
        let p = 2.0 * rng.next::<Vector3f>() - Vector3f::from(1.0);
        if p.norm_squared() >= 1.0 {
            continue;
        }
        return p;
    }
}
