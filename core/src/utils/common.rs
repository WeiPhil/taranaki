use crate::utils::{vector::Vector3f, Float};

/// Reflects a vector arround the normal assuming w is in local coordinates
#[inline(always)]
pub fn reflect(w: &Vector3f) -> Vector3f {
    Vector3f::new(-w.x, -w.y, w.z)
}

/**
 * Refracts a direction w in local coordinates given the transmitted cos(theta)
 * the eta and inv_eta (to avoid an expensive inversion)
*/
#[inline(always)]
pub fn refract(w: &Vector3f, cos_theta_t: Float, eta: Float, inv_eta: Float) -> Vector3f {
    let factor = if cos_theta_t < 0.0 { inv_eta } else { eta };
    Vector3f::new(factor * -w.x, factor * -w.y, cos_theta_t)
}

/// Schlick's approximation of the fresnel for dielectric
#[inline(always)]
pub fn schlick(cos_theta: Float, eta: Float) -> Float {
    let r0 = (1.0 - eta) / (1.0 + eta);
    let r0 = r0 * r0;
    r0 + (1.0 - r0) * (1.0 - cos_theta).powi(5)
}

/**
 *  Computes the fresnel and the transmitted direction's cos_theta for a given incident
 *  direction's cos_theta and the relative index of refraction assuming eta = int_ior/ext_ior.
 *  The function will swap the eta with inv_eta if cos_theta_i > 0.
 */
pub fn fresnel(cos_theta_i: Float, eta: Float, inv_eta: Float) -> (Float, Float) {
    if eta == 1.0 {
        return (-cos_theta_i, 0.0);
    }

    let mut cos_theta_i = cos_theta_i;

    let flip = cos_theta_i > 0.0;
    // Swap the relative index of refractions if we are coming from the exterior of the shape
    let factor;
    if flip {
        factor = inv_eta;
    } else {
        factor = eta;
        cos_theta_i = -cos_theta_i;
    }

    // Compute the squared sin_theta using Snell's law
    let sin_theta_sqr = factor * factor * (1.0 - cos_theta_i * cos_theta_i);

    // Total internal reflection when the square root would be undefined
    if sin_theta_sqr >= 1.0 {
        return (0.0, 1.0);
    }
    let mut cos_theta_t = (1.0 - sin_theta_sqr).sqrt();

    // The reflectance for s-polarized light
    let rs = (cos_theta_i - eta * cos_theta_t) / (cos_theta_i + eta * cos_theta_t);
    // The reflectance for p-polarized light
    let rp = (eta * cos_theta_i - cos_theta_t) / (eta * cos_theta_i + cos_theta_t);

    // Make sure the transmitted cos_theta is on the opposite side of the incident cos_theta
    if flip {
        cos_theta_t = -cos_theta_t
    }

    return (cos_theta_t, (rs * rs + rp * rp) * 0.5);
}
