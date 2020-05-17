use super::*;
use num::Float as math;
use random::PCG32;

pub fn square_to_random_unit_vector(sample: Point2f) -> Vector3f {
    let a = 2.0 * PI * sample.x();
    let z = 2.0 * sample.y() - 1.0;
    let r = math::sqrt(1.0 - z * z);
    Vector3f::from(&[r * math::cos(a), r * math::sin(a), z])
}

pub fn square_to_cosine_hemisphere(sample: Point2f) -> Vector3f {
    let phi = sample.y() * 2.0 * PI;
    let sin_theta = math::sqrt(*sample.x());
    let cos_theta = math::sqrt(1.0 - sample.x());
    let (sin_phi, cos_phi) = math::sin_cos(phi);
    Vector3f::from(&[sin_theta * cos_phi, sin_theta * sin_phi, cos_theta])
}

pub fn square_to_uniform_sphere(sample: Point2f) -> Vector3f {
    let z = 2.0 * sample.x() - 1.0;
    let r = math::sqrt(1.0 - (z * z));
    let phi = 2.0 * PI * sample.y();
    let (sin_phi, cos_phi) = math::sin_cos(phi);
    Vector3f::from(&[r * cos_phi, r * sin_phi, z])
}

pub fn square_to_uniform_disk(sample: Point2f) -> Point2f {
    let r = math::sqrt(*sample.x());
    let theta = 2.0 * PI * sample.y();
    let (sin_theta, cos_theta) = math::sin_cos(theta);
    return Point2f::from(&[r * sin_theta, r * cos_theta]);
}

pub fn random_in_unit_sphere(rng: &mut PCG32) -> Vector3f {
    loop {
        let p = rng.next::<Vector3f>() * 2.0 - 1.0;
        if p.norm_squared() >= 1.0 {
            continue;
        }
        return p;
    }
}
