use crate::base::{
    spectrum::{SampledWavelengths, Spectrum, SPECTRUM_SAMPLES},
    vector::{ComplexMatrix2f, Vector3f},
    ComplexFloat, ScalarFloat, PI,
};

// use crate::bsdfs::iridescent::ThinFilmLayer;

#[cfg(feature = "forward_autodiff")]
use crate::base::FloatTrait;

use super::{vector::Color3f, Float, EPSILON};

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
    if (eta - 1.0).abs() < EPSILON {
        return (Float::from(0.0), -cos_theta_i);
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
        return (Float::from(1.0), Float::from(0.0));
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

    ((rs * rs + rp * rp) * 0.5, cos_theta_t)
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

    let t0: Spectrum = eta_sqr - kappa_sqr - Spectrum::from(sin_theta_i_sqr);
    let a_sqr_plus_b_sqr: Spectrum = (t0 * t0 + 4.0 * eta_sqr * kappa_sqr).sqrt();

    let t1: Spectrum = a_sqr_plus_b_sqr + Spectrum::from(cos_theta_i_sqr);
    let a: Spectrum = (0.5 * (a_sqr_plus_b_sqr + t0)).sqrt();
    let t2: Spectrum = 2.0 * a * cos_theta_i;
    // The reflectance for s-polarized (German - senkrecht) light
    let rs: Spectrum = (t1 - t2) / (t1 + t2);

    let t3: Spectrum =
        cos_theta_i_sqr * a_sqr_plus_b_sqr + Spectrum::from(sin_theta_i_sqr * sin_theta_i_sqr);
    let t4: Spectrum = t2 * sin_theta_i_sqr;
    // The reflectance for p-polarized (parallel) light
    let rp: Spectrum = (rs * (t3 - t4)) / (t3 + t4);

    0.5 * (rp + rs)
}

fn gulbrandsen_eta(r: Float, g: Float) -> Float {
    g * (1.0 - r) / (1.0 + r) + (1.0 - g) * (1.0 + r.sqrt()) / (1.0 - r.sqrt())
}
fn gulbrandsen_kappa(eta: Float, r: Float) -> Float {
    (1.0 / (1.0 - r) * ((r * (eta + 1.0) * (eta + 1.0)) - (eta - 1.0) * (eta - 1.0))).sqrt()
}

/// Gulbrandsen artistic mapping for conductor's eta and kappa given the reflectivity r and the edge tint g
pub fn gulbrandsen_mapping(r: Color3f, g: Color3f) -> (Color3f, Color3f) {
    let eta = Color3f::from_iterator(r.iter().zip(g.iter()).map(|(r, g)| gulbrandsen_eta(*r, *g)));

    let kappa = Color3f::from_iterator(
        r.iter()
            .zip(eta.iter())
            .map(|(r, eta)| gulbrandsen_kappa(*eta, *r)),
    );

    (eta, kappa)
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

macro_rules! sqr {
    ($v:expr) => {
        $v * $v
    };
}

/// Helper function for computing the exact complex fresnel
fn ub_vb(
    eta_a: ScalarFloat,
    eta_b: ScalarFloat,
    kappa_b: ScalarFloat,
    cos_theta_a: ScalarFloat,
) -> (ScalarFloat, ScalarFloat) {
    let sin_theta_a_sqr = 1.0 - sqr!(cos_theta_a);
    let u = sqr!(eta_b) - sqr!(kappa_b) - sqr!(eta_a) * sin_theta_a_sqr;
    let v = (sqr!(u) + 4.0 * sqr!(eta_b) * sqr!(kappa_b)).sqrt();
    let u_b = ((u + v) * 0.5).sqrt();
    let v_b = ((-u + v) * 0.5).sqrt();
    (u_b, v_b)
}

/// Compute the amplitude of the reflectance due to a dielectic on top of a conductor
/// for perpendicular and parrallel polarisation. (See Principle of Optics 7ed, Born and Wolf, pp.753-754)
pub fn fresnel_amplitude_exact(
    eta_a: ScalarFloat,
    eta_b: ScalarFloat,
    kappa_b: ScalarFloat,
    cos_theta_a: ScalarFloat,
) -> (ScalarFloat, ScalarFloat) {
    let (u_b, v_b) = ub_vb(eta_a, eta_b, kappa_b, cos_theta_a);

    let r_s_num = sqr!(eta_a * cos_theta_a - u_b) + sqr!(v_b);
    let r_s_denom = sqr!(eta_a * cos_theta_a + u_b) + sqr!(v_b);
    let r_s = r_s_num / r_s_denom;

    let c1 = (sqr!(eta_b) - sqr!(kappa_b)) * cos_theta_a;
    let c2 = eta_a * u_b;
    let c3 = 2.0 * eta_b * kappa_b * cos_theta_a;
    let c4 = eta_a * v_b;
    let r_p_num = sqr!(c1 - c2) + sqr!(c3 - c4);
    let r_p_denom = sqr!(c1 + c2) + sqr!(c3 + c4);

    let r_p = r_p_num / r_p_denom;
    (r_s, r_p)
}

/// Compute the phase of the reflectance due to a dielectic on top of a conductor
/// for perpendicular and parrallel polarisation. (See Principle of Optics 7ed, Born and Wolf, pp.753-754)
pub fn fresnel_phase_exact(
    eta_a: ScalarFloat,
    eta_b: ScalarFloat,
    kappa_b: ScalarFloat,
    cos_theta_a: ScalarFloat,
) -> (ScalarFloat, ScalarFloat) {
    let (u_b, v_b) = ub_vb(eta_a, eta_b, kappa_b, cos_theta_a);

    let phi_s = (2.0 * v_b * eta_a * cos_theta_a)
        .atan2(sqr!(u_b) + sqr!(v_b) - sqr!(eta_a) * sqr!(cos_theta_a));

    let phi_p_num = 2.0
        * eta_a
        * cos_theta_a
        * (2.0 * eta_b * kappa_b * u_b + (sqr!(kappa_b) - sqr!(eta_b)) * v_b);

    let phi_p_denom = sqr!(sqr!(eta_b) + sqr!(kappa_b)) * sqr!(cos_theta_a)
        - sqr!(eta_a) * (sqr!(u_b) + sqr!(v_b));

    let phi_p = phi_p_num.atan2(phi_p_denom);

    (phi_s, phi_p)
}

/// Compute the reflectance of a thin film on top of a conductor
/// accounting for diffraction due to wavelength
pub fn thin_film_conductor_reflectance(
    eta_ext: ScalarFloat,
    eta_film: ScalarFloat,
    eta_base: ScalarFloat,
    kappa_base: ScalarFloat,
    film_thickness: ScalarFloat,
    cos_theta_i: ScalarFloat,
    sampled_wavelengths: &SampledWavelengths,
) -> Spectrum {
    // Reference model for spectral rendering

    let sampled_wavelengths = Spectrum::from(sampled_wavelengths);

    let cos_theta_1 = cos_theta_i;

    // Compute dielectric thin-film reflectance and transmitted direction
    let (cos_theta_2, r_s_12, r_p_12, r_s_12_sqr, r_p_12_sqr);
    {
        // Scale depending on incident direction
        let scale = eta_ext / eta_film;

        // Compute the squared sin_theta using Snell's law
        let sin_theta_1_sqr = sqr!(scale) * (1.0 - sqr!(cos_theta_1));

        // Total internal reflection when the square root is
        if sin_theta_1_sqr >= 1.0 {
            r_s_12 = Spectrum::from(1.0);
            r_p_12 = Spectrum::from(1.0);
            r_s_12_sqr = Spectrum::from(1.0);
            r_p_12_sqr = Spectrum::from(1.0);

            cos_theta_2 = cos_theta_1;
        } else {
            cos_theta_2 = (1.0 - sin_theta_1_sqr).sqrt();

            let (phi_12_s, phi_12_p) = fresnel_phase_exact(eta_ext, eta_film, 0.0, cos_theta_1);

            let r_12_sqr = fresnel_amplitude_exact(eta_ext, eta_film, 0.0, cos_theta_1);

            r_s_12_sqr = Spectrum::from(r_12_sqr.0);
            r_p_12_sqr = Spectrum::from(r_12_sqr.1);
            r_s_12 = r_s_12_sqr.sqrt() * phi_12_s.cos();
            r_p_12 = r_p_12_sqr.sqrt() * phi_12_p.cos();
        }
    }

    // Compute conductor amplitude and phase
    let (rho_23_s_sqr, rho_23_p_sqr) =
        fresnel_amplitude_exact(eta_film, eta_base, kappa_base, cos_theta_2);

    let (rho_23_s_sqr, rho_23_p_sqr) = (Spectrum::from(rho_23_s_sqr), Spectrum::from(rho_23_p_sqr));

    let (phi_23_s, phi_23_p) = fresnel_phase_exact(eta_film, eta_base, kappa_base, cos_theta_2);

    let (phi_23_s, phi_23_p) = (Spectrum::from(phi_23_s), Spectrum::from(phi_23_p));

    let (rho_23_s, rho_23_p) = (rho_23_s_sqr.sqrt(), rho_23_p_sqr.sqrt());

    // Compute phase shift due to optical path difference and wavelength
    let beta = 2.0 * PI / sampled_wavelengths * eta_film * film_thickness * cos_theta_2;

    // Compute thin film conductor reflectance
    let airy_s =
        (r_s_12_sqr + rho_23_s_sqr + 2.0 * r_s_12 * rho_23_s * (phi_23_s + 2.0 * beta).cos())
            / (Spectrum::from(1.0)
                + r_s_12_sqr * rho_23_s_sqr
                + 2.0 * r_s_12 * rho_23_s * (phi_23_s + 2.0 * beta).cos());

    let airy_p =
        (r_p_12_sqr + rho_23_p_sqr + 2.0 * r_p_12 * rho_23_p * (phi_23_p + 2.0 * beta).cos())
            / (Spectrum::from(1.0)
                + r_p_12_sqr * rho_23_p_sqr
                + 2.0 * r_p_12 * rho_23_p * (phi_23_p + 2.0 * beta).cos());

    (airy_s + airy_p) * 0.5
}

/// Compute the reflectance of a thin film on top of a conductor
/// accounting for diffraction due to wavelength
pub fn thin_film_dielectric_reflectance(
    eta_ext: ScalarFloat,
    eta_film: ScalarFloat,
    eta_base: ScalarFloat,
    film_thickness: ScalarFloat,
    cos_theta_i: ScalarFloat,
    sampled_wavelengths: &SampledWavelengths,
) -> (Spectrum, ScalarFloat) {
    // Reference model for spectral rendering
    let sampled_wavelengths = Spectrum::from(sampled_wavelengths);

    let (cos_theta_1, eta_a, eta_b) = if cos_theta_i > 0.0 {
        (cos_theta_i, eta_ext, eta_base)
    } else {
        (cos_theta_i.abs(), eta_base, eta_ext)
    };

    // Compute dielectric thin-film reflectance and transmitted direction
    let (cos_theta_2, r_s_12, r_p_12, r_s_12_sqr, r_p_12_sqr);
    {
        // Scale depending on incident direction
        let scale = eta_a / eta_film;

        // Compute the squared sin_theta using Snell's law
        let sin_theta_1_sqr = sqr!(scale) * (1.0 - sqr!(cos_theta_1));

        // Total internal reflection when the square root is undefined
        if sin_theta_1_sqr >= 1.0 {
            return (Spectrum::from(1.0), 0.0);
        } else {
            cos_theta_2 = (1.0 - sin_theta_1_sqr).sqrt();

            let (phi_12_s, phi_12_p) = fresnel_phase_exact(eta_a, eta_film, 0.0, cos_theta_1);

            let r_12_sqr = fresnel_amplitude_exact(eta_a, eta_film, 0.0, cos_theta_1);

            r_s_12_sqr = Spectrum::from(r_12_sqr.0);
            r_p_12_sqr = Spectrum::from(r_12_sqr.1);
            r_s_12 = r_s_12_sqr.sqrt() * phi_12_s.cos();
            r_p_12 = r_p_12_sqr.sqrt() * phi_12_p.cos();
        }
    }

    // Compute dielectric thin-film reflectance and transmitted direction
    let (mut cos_theta_3, r_s_23, r_p_23, r_s_23_sqr, r_p_23_sqr);
    {
        // Scale depending on incident direction
        let scale = eta_film / eta_b;

        // Compute the squared sin_theta using Snell's law
        let sin_theta_2_sqr = sqr!(scale) * (1.0 - sqr!(cos_theta_2));

        // Total internal reflection when the square root is undefined
        if sin_theta_2_sqr >= 1.0 {
            return (Spectrum::from(1.0), 0.0);
        } else {
            cos_theta_3 = (1.0 - sin_theta_2_sqr).sqrt();

            let (phi_23_s, phi_23_p) = fresnel_phase_exact(eta_film, eta_b, 0.0, cos_theta_2);

            let r_23_sqr = fresnel_amplitude_exact(eta_film, eta_b, 0.0, cos_theta_2);

            r_s_23_sqr = Spectrum::from(r_23_sqr.0);
            r_p_23_sqr = Spectrum::from(r_23_sqr.1);
            r_s_23 = r_s_23_sqr.sqrt() * phi_23_s.cos();
            r_p_23 = r_p_23_sqr.sqrt() * phi_23_p.cos();
        }
    }

    // Compute phase shift due to optical path difference and wavelength
    let beta = 2.0 * PI / sampled_wavelengths * eta_film * film_thickness * cos_theta_2;

    // Compute thin film conductor reflectance
    let airy_s = (r_s_12_sqr + r_s_23_sqr + 2.0 * r_s_12 * r_s_23 * (2.0 * beta).cos())
        / (Spectrum::from(1.0)
            + r_s_12_sqr * r_s_23_sqr
            + 2.0 * r_s_12 * r_s_23 * (2.0 * beta).cos());

    let airy_p = (r_p_12_sqr + r_p_23_sqr + 2.0 * r_p_12 * r_p_23 * (2.0 * beta).cos())
        / (Spectrum::from(1.0)
            + r_p_12_sqr * r_p_23_sqr
            + 2.0 * r_p_12 * r_p_23 * (2.0 * beta).cos());

    // Make sure the transmitted angle is opposite to the incoming one
    // (assumes cos_theta_3 is always positive first)
    cos_theta_3 *= -cos_theta_i.signum();

    ((airy_s + airy_p) * 0.5, cos_theta_3)
}

// fn characteristic_matrix(
//     n: ScalarFloat,
//     z: ScalarFloat,
//     cos_theta_i: ScalarFloat,
//     sampled_wavelengths: &Spectrum,
//     parallel: bool,
// ) -> Vec<ComplexMatrix2f> {
//     let p = if parallel {
//         n * cos_theta_i
//     } else {
//         1.0 / n * cos_theta_i
//     };
//     let k0s = 2.0 * PI / sampled_wavelengths;
//     let inners = k0s * n * z * cos_theta_i;

//     let mut characteristic_matrices = Vec::new();
//     for inner in inners.into_iter() {
//         let m11 = ComplexFloat::new(inner.cos(), Float::from(0.0));
//         let m12 = ComplexFloat::new(Float::from(0.0), -1.0 / p * inner.sin());
//         let m21 = ComplexFloat::new(Float::from(0.0), -p * inner.sin());
//         let m22 = m11;
//         characteristic_matrices.push(ComplexMatrix2f::new(m11, m12, m21, m22))
//     }
//     characteristic_matrices
// }

fn cos_theta_transmitted(
    cos_theta_1: ScalarFloat,
    n1: ScalarFloat,
    n2: ScalarFloat,
) -> (ScalarFloat, bool) {
    debug_assert!(cos_theta_1 >= 0.0);
    //Scale depending on incident direction
    let scale = n1 / n2;
    //Compute the squared sin_theta using Snell's law
    let sin_theta_1_sqr = sqr!(scale) * (1.0 - sqr!(cos_theta_1));

    if sin_theta_1_sqr >= 1.0 {
        (0.0, true)
    } else {
        let cos_theta_2 = (1.0 - sin_theta_1_sqr).sqrt();
        (cos_theta_2, false)
    }
}

// pub fn multilayered_thin_film_reflectance(
//     layers: &Vec<ThinFilmLayer>,
//     mut cos_theta_i: ScalarFloat,
//     sampled_wavelengths: &SampledWavelengths,
// ) -> (Spectrum, ScalarFloat) {
//     let sampled_wavelengths = Spectrum::from(sampled_wavelengths);

//     let num_layers = layers.len();
//     if num_layers < 2 {
//         error!("At least two layers need to be specified! Assuming fully transmissive material.");
//         return (Spectrum::from(0.0), -cos_theta_i);
//     }

//     let reversed = cos_theta_i < 0.0;
//     // Reverse the order if coming from the other side of the material
//     let (first_layer, last_layer);
//     let mut layers_iter: Box<dyn Iterator<Item = _>> = if reversed {
//         cos_theta_i = cos_theta_i.abs();
//         first_layer = &layers[num_layers - 1];
//         last_layer = &layers[0];
//         Box::new(layers.iter().rev())
//     } else {
//         first_layer = &layers[0];
//         last_layer = &layers[num_layers - 1];
//         Box::new(layers.iter())
//     };

//     let mut m_final_all_par = vec![ComplexMatrix2f::identity(); SPECTRUM_SAMPLES];
//     let mut m_final_all_perp = vec![ComplexMatrix2f::identity(); SPECTRUM_SAMPLES];

//     let p1 = first_layer.eta * cos_theta_i;
//     let q1 = 1.0 / first_layer.eta * cos_theta_i;

//     let mut layer = layers_iter.next().unwrap();
//     loop {
//         debug_assert!(cos_theta_i >= 0.0);

//         // Compute the characteristic matrices for each wavelenght/channel
//         // for both parrallel and perpendicular polarization
//         let m_layer_all_par = characteristic_matrix(
//             layer.eta,
//             layer.thickness,
//             cos_theta_i,
//             &sampled_wavelengths,
//             true,
//         );
//         let m_layer_all_perp = characteristic_matrix(
//             layer.eta,
//             layer.thickness,
//             cos_theta_i,
//             &sampled_wavelengths,
//             false,
//         );

//         for (m_final, m_layer) in m_final_all_par.iter_mut().zip(m_layer_all_par) {
//             *m_final *= m_layer;
//         }

//         for (m_final, m_layer) in m_final_all_perp.iter_mut().zip(m_layer_all_perp) {
//             *m_final *= m_layer;
//         }

//         if let Some(next_layer) = layers_iter.next() {
//             let (cos_theta_t, tir) = cos_theta_transmitted(cos_theta_i, layer.eta, next_layer.eta);
//             cos_theta_i = cos_theta_t;
//             if tir {
//                 return (Spectrum::from(1.0), 0.0);
//             }
//             layer = next_layer;
//         } else {
//             break;
//         }
//     }

//     // compute reflectivity from M
//     let pl = last_layer.eta * cos_theta_i;
//     let ql = 1.0 / last_layer.eta * cos_theta_i;

//     let mut reflectivity_par = Spectrum::from(0.0);
//     for (i, m_final) in m_final_all_par.iter().enumerate() {
//         let a = (m_final[(0, 0)] + m_final[(0, 1)] * pl) * p1;
//         let b = m_final[(1, 0)] + m_final[(1, 1)] * pl;

//         reflectivity_par[i] = ((a - b) / (a + b)).abs();
//     }

//     let mut reflectivity_perp = Spectrum::from(0.0);
//     for (i, m_final) in m_final_all_perp.iter().enumerate() {
//         let a = (m_final[(0, 0)] + m_final[(0, 1)] * ql) * q1;
//         let b = m_final[(1, 0)] + m_final[(1, 1)] * ql;

//         reflectivity_perp[i] = ((a - b) / (a + b)).abs();
//     }

//     // Make sure the transmitted angle is opposite to the incoming one
//     (
//         0.5 * (sqr!(reflectivity_par) + sqr!(reflectivity_perp)),
//         if !reversed { -cos_theta_i } else { cos_theta_i },
//     )
// }

// #[test]
// fn index_matched_thin_film_dielectric_equals_simple_dielectric() {
//     use approx::abs_diff_eq;

//     let cos_theta_i_pos = (0.5 as ScalarFloat).cos();
//     let cos_theta_i_neg = (-0.5 as ScalarFloat).cos();
//     let cos_theta_i_small = (0.001 as ScalarFloat).cos();

//     let configurations = [
//         (cos_theta_i_pos, 1.0, 1.0, 2.0),
//         (cos_theta_i_neg, 1.0, 1.0, 2.0),
//         (cos_theta_i_pos, 1.5, 1.5, 2.0),
//         (cos_theta_i_neg, 1.5, 1.5, 2.0),
//         (cos_theta_i_pos, 1.0, 1.0, 1.5),
//         (cos_theta_i_neg, 1.0, 1.0, 1.5),
//         (cos_theta_i_pos, 1.0, 1.5, 1.5),
//         (cos_theta_i_neg, 1.0, 1.5, 1.5),
//         (cos_theta_i_pos, 1.5, 2.0, 2.0),
//         (cos_theta_i_neg, 1.5, 2.0, 2.0),
//         (cos_theta_i_small, 1.0, 1.0, 2.0),
//         (cos_theta_i_small, 1.0, 1.0, 2.0),
//         (cos_theta_i_small, 1.5, 1.5, 2.0),
//         (cos_theta_i_small, 1.5, 1.5, 2.0),
//         (cos_theta_i_small, 1.0, 1.0, 1.5),
//         (cos_theta_i_small, 1.0, 1.0, 1.5),
//         (cos_theta_i_small, 1.0, 1.5, 1.5),
//         (cos_theta_i_small, 1.0, 1.5, 1.5),
//         (cos_theta_i_small, 1.5, 2.0, 2.0),
//         (cos_theta_i_small, 1.5, 2.0, 2.0),
//     ];

//     for (cos_theta_i, ior_ext, ior_film, ior_base) in configurations {
//         let (reflectance, cos_theta_t_1) = thin_film_dielectric_reflectance(
//             ior_ext,
//             ior_film,
//             ior_base,
//             30.0, // should be film thickness independent
//             cos_theta_i,
//             &SampledWavelengths::from(580.0),
//         );

//         let (f, cos_theta_t_2) = fresnel(cos_theta_i, ior_base / ior_ext, ior_ext / ior_base);
//         assert!(abs_diff_eq!(reflectance[0], f));
//         assert!(abs_diff_eq!(cos_theta_t_1, cos_theta_t_2));
//     }
// }

// #[test]
// fn multi_thin_film_dielectric_equals_thin_film_dielectric() {
//     use crate::bsdfs::iridescent::ThinFilmLayerConfig;
//     use approx::abs_diff_eq;

//     let cos_theta_i_pos = (0.5 as ScalarFloat).cos();
//     let cos_theta_i_neg = (-0.5 as ScalarFloat).cos();

//     // (cos_theta,ior_ext,ior_film,ior_base,film_thickness)
//     let configurations = [
//         (cos_theta_i_pos, 1.0, 1.2, 1.2, 400.0),
//         (cos_theta_i_neg, 1.0, 1.2, 1.2, 200.0),
//         (cos_theta_i_pos, 1.0, 1.2, 2.0, 400.0),
//         (cos_theta_i_neg, 1.0, 1.2, 2.0, 200.0),
//         (cos_theta_i_pos, 1.5, 1.2, 2.0, 100.0),
//         (cos_theta_i_neg, 1.5, 1.2, 2.0, 400.0),
//         (cos_theta_i_pos, 1.0, 1.4, 1.5, 200.0),
//         (cos_theta_i_neg, 1.0, 1.4, 1.5, 100.0),
//         (cos_theta_i_pos, 1.0, 1.5, 1.0, 300.0),
//         (cos_theta_i_neg, 1.0, 1.5, 1.0, 50.0),
//     ];

//     for (cos_theta_i, ior_ext, ior_film, ior_base, film_thickness) in configurations {
//         let layer_ext = ThinFilmLayerConfig::new(ior_ext, 20.0).into();
//         let layer_film = ThinFilmLayerConfig::new(ior_film, film_thickness).into();
//         let layer_base = ThinFilmLayerConfig::new(ior_base, 200.0).into();
//         let layers = vec![layer_ext, layer_film, layer_base];

//         let (reflectance_a, cos_theta_t_a) = multilayered_thin_film_reflectance(
//             &layers,
//             cos_theta_i,
//             &SampledWavelengths::from(580.0),
//         );

//         let (reflectance_b, cos_theta_t_b) = thin_film_dielectric_reflectance(
//             ior_ext,
//             ior_film,
//             ior_base,
//             film_thickness,
//             cos_theta_i,
//             &SampledWavelengths::from(580.0),
//         );

//         assert!(abs_diff_eq!(reflectance_a, reflectance_b));
//         assert!(abs_diff_eq!(cos_theta_t_a, cos_theta_t_b));
//     }
// }
