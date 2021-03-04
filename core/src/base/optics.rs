use crate::base::{spectrum::Spectrum, vector::Vector3f, Float};

/// Reflects a vector arround the normal assuming w is in local coordinates
pub fn reflect(w: &Vector3f) -> Vector3f {
    Vector3f::new(-w.x, -w.y, w.z)
}

pub fn reflect_around(w: &Vector3f, n: &Vector3f) -> Vector3f {
    (2.0 * n.dot(w) * n) - w
}

/**
 * Refracts a direction w in local coordinates given the transmitted cos(theta)
 * the eta and inv_eta (to avoid an expensive inversion)
*/
pub fn refract(w: &Vector3f, cos_theta_t: Float, eta: Float, inv_eta: Float) -> Vector3f {
    let factor = if cos_theta_t < 0.0 { inv_eta } else { eta };
    Vector3f::new(factor * -w.x, factor * -w.y, cos_theta_t)
}

/// Refract a vector around an arbitrary normal
pub fn refract_around(
    w: &Vector3f,
    n: &Vector3f,
    cos_theta_t: Float,
    eta: Float,
    inv_eta: Float,
) -> Vector3f {
    let factor = if cos_theta_t < 0.0 { inv_eta } else { eta };
    n * (w.dot(n) * factor + cos_theta_t) - w * factor
}

/// Schlick's approximation of the fresnel for dielectric
pub fn fresnel_schlick(cos_theta: Float, eta: Float) -> Float {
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
    if (eta - 1.0).abs() < Float::EPSILON {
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

    // The reflectance for s-polarized (German - senkrecht) light
    let rs = (cos_theta_i - eta * cos_theta_t) / (cos_theta_i + eta * cos_theta_t);
    // The reflectance for p-polarized (parallel) light
    let rp = (eta * cos_theta_i - cos_theta_t) / (eta * cos_theta_i + cos_theta_t);

    // Make sure the transmitted cos_theta is on the opposite side of the incident cos_theta
    if flip {
        cos_theta_t = -cos_theta_t
    }

    return (cos_theta_t, (rs * rs + rp * rp) * 0.5);
}

/**
 *  Computes the complex fresnel and the transmitted direction's cos_theta for a given incident
 *  direction's cos_theta and the complex index of refraction given by ior = eta + i * kappa
 *  The function assumes that the exterior medium is always a dielectric medium with ior n_i.
 *  We then define eta = n_t / n_i and kappa = k_t / eta_i where the complex index of refraction
 *  of the conductor is n_complex = n_t + i * k_t.
 *  More info in https://seblagarde.wordpress.com/2013/04/29/memo-on-fresnel-equations/
 */
pub fn fresnel_complex_exact(cos_theta_i: Float, eta: &Spectrum, kappa: &Spectrum) -> Spectrum {
    let cos_theta_i_sqr = cos_theta_i * cos_theta_i;
    let sin_theta_i_sqr = 1.0 - cos_theta_i_sqr;
    let eta_sqr = eta * eta;
    let kappa_sqr = kappa * kappa;

    let t0: Spectrum = &eta_sqr - &kappa_sqr - Spectrum::repeat(sin_theta_i_sqr);
    let a_sqr_plus_b_sqr: Spectrum = (t0 * t0 + 4.0 * eta_sqr * kappa_sqr).sqrt();

    let t1: Spectrum = a_sqr_plus_b_sqr + Spectrum::repeat(cos_theta_i_sqr);
    let a: Spectrum = (0.5 * (a_sqr_plus_b_sqr + t0)).sqrt();
    let t2: Spectrum = 2.0 * a * cos_theta_i;
    // The reflectance for s-polarized (German - senkrecht) light
    let rs: Spectrum = (t1 - t2) / (t1 + t2);

    let t3: Spectrum =
        cos_theta_i_sqr * a_sqr_plus_b_sqr + Spectrum::repeat(sin_theta_i_sqr * sin_theta_i_sqr);
    let t4: Spectrum = t2 * sin_theta_i_sqr;
    // The reflectance for p-polarized (parallel) light
    let rp: Spectrum = (rs * (t3 - t4)) / (t3 + t4);

    0.5 * (rp + rs)
}

// /**
//  *  This is a faster approximation of fresnel_complex_exact assuming only an air-conductor interface
//  *  with ior_air = 1.0 instead of 1.000293.
//  */
// pub fn fresnel_complex_approx(cos_theta_i: Float, eta: Color3f, kappa: Color3f) -> Float {
//     let cos_theta_i_sqr = cos_theta_i * cos_theta_i;
//     let sin_theta_i_sqr = 1.0 - cos_theta_i_sqr;
//     let eta_sqr = eta * eta;
//     let kappa_sqr = kappa * kappa;

//     let t0 = eta_sqr - kappa_sqr - sin_theta_i_sqr;
//     let a2plusb2 = (t0 * t0 + 4 * eta_sqr * kappa_sqr).sqrt();
//     let t1 = a2plusb2 + cos_theta_i_sqr;
//     let a = (0.5 * (a2plusb2 + t0)).sqrt();
//     let t2 = 2.0 * a * cos_theta_i;
//     // The reflectance for s-polarized (German - senkrecht) light
//     let rs = (t1 - t2) / (t1 + t2);

//     let t3 = cos_theta_i_sqr * a2plusb2 + sin_theta_i_sqr * sin_theta_i_sqr;
//     let t4 = t2 * sin_theta_i_sqr;
//     // The reflectance for p-polarized (parallel) light
//     let rp = rs * (t3 - t4) / (t3 + t4);

//     0.5 * (rp + rs)
// }
