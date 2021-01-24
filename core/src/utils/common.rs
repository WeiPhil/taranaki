use crate::utils::{vector::Vector3f, Float};

/// Reflects a ray in world coordinates
#[inline(always)]
pub fn reflect_world(w: &Vector3f, n: &Vector3f) -> Vector3f {
    w - (2.0 * w.dot(n) * n)
}

/// Reflects a vector arround the normal assuming w is in local coordinates
#[inline(always)]
pub fn reflect(w: &Vector3f) -> Vector3f {
    Vector3f::new(-w.x, -w.y, w.z)
}

/// Schlick's approximation of the fresnel for dielectric
pub fn schlick(cos_theta: Float, eta: Float) -> Float {
    let r0 = (1.0 - eta) / (1.0 + eta);
    let r0 = r0 * r0;
    r0 + (1.0 - r0) * (1.0 - cos_theta).powi(5)
}

/**
 *  Computes the fresnel for a given incident ray cos_theta and the material's interior
 *  and exterior index of refraction. The function will automatically swap the ior arguments if
 *  cos_theta is < 0 and negate the cos_theta for further use. If this is not desired
 *  `fresnel_no_swap` can be used instead.
 */
// pub fn fresnel(cos_theta_i: Float, eta_i: &mut Float, eta_t: &mut Float) -> Float {
//     if eta_i == eta_t {
//         return 0.0;
//     }

//     // Swap the relative index of refractions if we are on the inside of the shape
//     if cos_theta_i < 0.0 {
//         std::mem::swap(&mut eta_i, &mut eta_t);
//         cos_theta_i = -cos_theta_i;
//     }

//     /* Using Snell's law, calculate the squared sine of the
//     angle between the normal and the transmitted ray */
//     let eta = eta_i / eta_t;
//     let sin_theta_sqr = eta * eta * (1.0 - cos_theta_i * cos_theta_i);

//     // Total internal reflection!
//     if sin_theta_sqr > 1.0 {
//         return 1.0;
//     }
//     let cos_theta_t = (1.0 - sin_theta_sqr).sqrt();

//     // The reflectance for s-polarized light
//     let rs =
//         (eta_i * cos_theta_i - eta_t * cos_theta_t) / (eta_i * cos_theta_i + eta_t * cos_theta_t);
//     // The reflectance for p-polarized light
//     let rp =
//         (eta_t * cos_theta_i - eta_i * cos_theta_t) / (eta_t * cos_theta_i + eta_i * cos_theta_t);

//     return (rs * rs + rp * rp) * 0.5;
// }

/**
 *  Computes the fresnel and the transmitted cos_theta for a given incident cos_theta and
 *  the material's interior and exterior index of refraction. The function will assume that
 *  the cos_theta is > 0 and won't swap the ior arguments.
 *  If this is not desired `fresnel` can be used instead.
 */
pub fn fresnel_no_swap(cos_theta_i: Float, int_ior: Float, ext_ior: Float) -> (Float, Float) {
    // Incident index of refraction
    let mut eta_i = int_ior;
    // Transmitted index of refraction
    let mut eta_t = ext_ior;
    let mut cos_theta_i = cos_theta_i;

    if int_ior == ext_ior {
        return (0.0, 0.0);
    }

    // Swap the relative index of refractions if we are on the inside of the shape
    if cos_theta_i < 0.0 {
        std::mem::swap(&mut eta_i, &mut eta_t);
        cos_theta_i = -cos_theta_i;
    }

    /* Using Snell's law, calculate the squared sine of the
    angle between the normal and the transmitted ray */
    let eta = eta_i / eta_t;
    let sin_theta_sqr = eta * eta * (1.0 - cos_theta_i * cos_theta_i);

    // Total internal reflection!
    if sin_theta_sqr > 1.0 {
        return (0.0, 1.0);
    }
    let cos_theta_t = (1.0 - sin_theta_sqr).sqrt();

    // The reflectance for s-polarized light
    let rs =
        (eta_i * cos_theta_i - eta_t * cos_theta_t) / (eta_i * cos_theta_i + eta_t * cos_theta_t);
    // The reflectance for p-polarized light
    let rp =
        (eta_t * cos_theta_i - eta_i * cos_theta_t) / (eta_t * cos_theta_i + eta_i * cos_theta_t);

    return (cos_theta_t, (rs * rs + rp * rp) * 0.5);
}
