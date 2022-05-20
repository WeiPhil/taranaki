use super::{
    frame::Frame,
    vector::{Normal3f, Vector2f, Vector2fs, Vector3f},
    Float, ScalarFloat, EPSILON, INV_SQRT_PI, PI,
};

#[cfg(feature = "forward_autodiff")]
use crate::base::FloatTrait;

use statrs::function::erf::*;

#[enum_dispatch(MicrofacetDistInterface)]
#[derive(Debug, Clone)]
pub enum MicrofacetDist {
    Beckmann(BeckmannDistribtion),
    Ggx(GgxDistribution),
}

#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize)]
pub enum MicrofacetDistType {
    Beckmann,
    Ggx,
}

impl MicrofacetDist {
    pub fn new(alpha_x: Float, alpha_y: Float, dist_type: MicrofacetDistType) -> MicrofacetDist {
        match dist_type {
            MicrofacetDistType::Beckmann => BeckmannDistribtion::new(alpha_x, alpha_y).into(),
            MicrofacetDistType::Ggx => GgxDistribution::new(alpha_x, alpha_y).into(),
        }
    }
}

/**
 * Helper function to computer the projected roughness onto the outgoing direction
 * from an anisotropic roughness (alpha_x,alpha_y) alphaas described in
 * "Understanding the Masking-Shadowing Function in Microfacet-Based BRDFs, Eric Heitz JCGT 2014"
*/
fn projected_roughness(w: &Vector3f, alpha_x: Float, alpha_y: Float) -> Float {
    let inv_sin_theta_sqr = 1.0 / Frame::sin_theta_sqr(w);

    if (alpha_x - alpha_y).abs() < EPSILON || inv_sin_theta_sqr <= 0.0 {
        return alpha_x;
    }

    let cos_phi_sqr = w.x * w.x * inv_sin_theta_sqr;
    let sin_phi_sqr = w.y * w.y * inv_sin_theta_sqr;

    (cos_phi_sqr * alpha_x * alpha_x + sin_phi_sqr * alpha_y * alpha_y).sqrt()
}

/**
 *  A trait for Microfacet Distribution with isotropic or anisotropic roughness.
 *  Every implementation has two sampling techniques and associated pdfs :
 *  `sample_naive` samples the distribution of microfacet normals (including non-visible ones)
 *  `sample`, on the other hand, samples the distribution of _visible_ normals and should
 *  be preferred as it greatly reduces the variance of the estimator.
 */
#[enum_dispatch]
pub trait MicrofacetDistInterface {
    /// Evaluates the microfacet distribution for the given microfacet normal
    fn eval(&self, m: &Normal3f) -> Float;

    /// Samples the visible distribution of microfacet normals
    fn sample(&self, wi: &Vector3f, sample: Vector2f) -> Normal3f;

    /// Samples the distribution of microfacet normals (including non visible ones)
    fn sample_naive(&self, sample: Vector2f) -> Normal3f;

    /// Returns the probability of sampling the visible microfacet normal m
    fn pdf(&self, wi: &Vector3f, m: &Normal3f) -> Float {
        if Frame::cos_theta(wi) == 0.0 {
            Float::from(0.0)
        } else {
            self.smith_g1(wi, m) * wi.dot(m).abs() * self.eval(m) / Frame::cos_theta(wi).abs()
        }
    }

    /// Returns the probability of sampling a microfacet normal m
    fn pdf_naive(&self, m: &Normal3f) -> Float {
        self.eval(m) * Frame::cos_theta(m)
    }

    /// Computes the Smith function for a vector w and microfacet normal m
    fn smith_g1(&self, w: &Vector3f, m: &Vector3f) -> Float;

    /// Returns the shadow-masking function for given incident, outgoing directions and microfact normal
    fn shadow_masking(&self, wi: &Vector3f, wo: &Vector3f, m: &Vector3f) -> Float {
        self.smith_g1(wi, m) * self.smith_g1(wo, m)
    }

    /// Returns wether the distribution is isotropic
    fn isotropic(&self) -> bool;

    /// Returns wether the distribution is anisotropic
    fn anisotropic(&self) -> bool;

    // Returns the roughness parmeter of the distribution
    fn roughness(&self) -> Vector2f;
}

#[derive(Debug, Clone)]
pub struct BeckmannDistribtion {
    alpha_x: Float,
    alpha_y: Float,
}
#[derive(Debug, Clone)]
pub struct GgxDistribution {
    alpha_x: Float,
    alpha_y: Float,
}

impl BeckmannDistribtion {
    /// Creates a new microfacet model for a Beckmann distribution with roughness (alpha_x,alpha_y)
    pub fn new(alpha_x: Float, alpha_y: Float) -> Self {
        BeckmannDistribtion { alpha_x, alpha_y }
    }

    /**
     *  Adapted from "Importance Sampling Microfacet-Based BSDFs using
     *  the Distribution of Visible Normals, Eric Heitz and Eugene d'Eon, EGSR 2014"
     */
    fn sample_visible_11(theta_i: Float, sample: Vector2f) -> Vector2f {
        #[cfg(feature = "forward_autodiff")]
        {
            todo!();
        }
        #[cfg(not(feature = "forward_autodiff"))]
        {
            let mut sample = sample;
            let mut slope = Vector2f::zeros();

            /* Special case (normal incidence) */
            if theta_i < 1e-4 {
                let r = (-sample.x.ln()).sqrt();
                let (sin_phi, cos_phi) = (2.0 * PI * sample.y).sin_cos();
                return Vector2f::new(r * cos_phi, r * sin_phi);
            }

            // Precomputations
            let (sin_theta_i, cos_theta_i) = theta_i.sin_cos();
            let tan_theta_i = sin_theta_i / cos_theta_i;
            let a = 1.0 / tan_theta_i;
            let erf_a = erf(a as f64) as ScalarFloat;
            let exp_a2 = (-a * a).exp();

            let lambda = 0.5 * (erf_a - 1.0) + 0.5 * INV_SQRT_PI * exp_a2 / a;
            let g1 = 1.0 / (1.0 + lambda); // masking
            let c = 1.0 - g1 * erf_a;

            // sample slope X
            if sample.x < c {
                // rescale sample.x for reuse
                sample.x /= c;

                let w_1 = 0.5 * INV_SQRT_PI * sin_theta_i * exp_a2;
                let w_2 = cos_theta_i * (0.5 - 0.5 * erf_a);
                let p = w_1 / (w_1 + w_2);

                if sample.x < p {
                    sample.x /= p;
                    slope.x = -(-(sample.x * exp_a2).ln()).sqrt();
                } else {
                    sample.x = (sample.x - p) / (1.0 - p);
                    slope.x = erf_inv((sample.x - 1.0 - sample.x * erf_a) as f64) as ScalarFloat;
                }
            } else {
                // rescale sample.x
                sample.x = (sample.x - c) / (1.0 - c);
                slope.x = erf_inv(((-1.0 + 2.0 * sample.x) * erf_a) as f64) as Float;

                let p = (-slope.x * sin_theta_i + cos_theta_i) / (2.0 * cos_theta_i);

                if sample.y > p {
                    slope.x = -slope.x;
                    sample.y = (sample.y - p) / (1.0 - p);
                } else {
                    sample.y /= p;
                }
            }
            // sample slope Y
            slope.y = erf_inv((2.0 * sample.y - 1.0) as f64) as Float;

            slope
        }
    }
}

/**
 *  A Beckmann microfacet distribution implementation adapted from  
 *  "Importance Sampling Microfacet-Based BSDFs using the Distribution
 *  of Visible Normals, Eric Heitz and Eugene d'Eon, EGSR 2014"
 *
*/
impl MicrofacetDistInterface for BeckmannDistribtion {
    fn eval(&self, m: &Normal3f) -> Float {
        if Frame::cos_theta(m) <= 0.0 {
            return Float::from(0.0);
        }

        let cos_theta_sqr = Frame::cos_theta_sqr(m);
        let beckmann_exp = ((m.x * m.x) / (self.alpha_x * self.alpha_x)
            + (m.y * m.y) / (self.alpha_y * self.alpha_y))
            / cos_theta_sqr;

        let val = (-beckmann_exp).exp()
            / (PI * self.alpha_x * self.alpha_y * cos_theta_sqr * cos_theta_sqr);

        // Avoid numerical issues
        if val * Frame::cos_theta(m) < 1e-20 {
            Float::from(0.0)
        } else {
            val
        }
    }

    fn sample(&self, wi: &Vector3f, sample: Vector2f) -> Normal3f {
        /* Step 1: stretch wi */
        let wi = Vector3f::new(self.alpha_x * wi.x, self.alpha_y * wi.y, wi.z).normalize();

        /* Get polar coordinates */
        let mut theta = Float::from(0.0);
        let mut phi = Float::from(0.0);
        if wi.z < 0.99999 {
            theta = wi.z.acos();
            phi = wi.y.atan2(wi.x);
        }
        let (sin_phi, cos_phi) = phi.sin_cos();

        /* Step 2: simulate P22_{wi}(slope.x, slope.y, 1, 1) */
        let mut slope = Self::sample_visible_11(theta, sample);

        /* Step 3: rotate */
        slope = Vector2f::new(
            cos_phi * slope.x - sin_phi * slope.y,
            sin_phi * slope.x + cos_phi * slope.y,
        );

        /* Step 4: unstretch */
        slope.x *= self.alpha_x;
        slope.y *= self.alpha_y;

        /* Step 5: compute normal */
        let normalization = 1.0 / (slope.x * slope.x + slope.y * slope.y + 1.0).sqrt();

        Normal3f::new(
            -slope.x * normalization,
            -slope.y * normalization,
            normalization,
        )
    }

    // TODO : test correctness
    fn sample_naive(&self, sample: Vector2f) -> Normal3f {
        let (sin_phi_m, cos_phi_m);
        let alpha_sqr;

        if self.isotropic() {
            sin_phi_m = (2.0 * PI * sample.y).sin();
            cos_phi_m = (2.0 * PI * sample.y).cos();

            alpha_sqr = self.alpha_x * self.alpha_x;
        } else {
            let phi_m = (self.alpha_x / self.alpha_y * (PI + 2.0 * PI * sample.y).tan()).atan()
                + PI * (2.0 * sample.y + 0.5).floor();
            sin_phi_m = phi_m.sin();
            cos_phi_m = phi_m.cos();

            let cos_scale = cos_phi_m / self.alpha_x;
            let sin_scale = sin_phi_m / self.alpha_y;
            alpha_sqr = 1.0 / (cos_scale * cos_scale + sin_scale * sin_scale);
        }

        let tan_theta_m_sqr = alpha_sqr * -(1.0 - sample.x).ln();
        let cos_theta_m = 1.0 / (1.0 + tan_theta_m_sqr).sqrt();
        let sin_theta_m = (1.0 - cos_theta_m * cos_theta_m).max(0.0).sqrt();

        Normal3f::new(
            sin_theta_m * cos_phi_m,
            sin_theta_m * sin_phi_m,
            cos_theta_m,
        )
    }

    // Smith's accurate rational approximation from "Walter et al. , EGSR 2007"
    fn smith_g1(&self, w: &Vector3f, m: &Vector3f) -> Float {
        let abs_tan_theta = Frame::tan_theta(w).abs();

        // we check the sign or if one is zero
        if m.dot(w) * Frame::cos_theta(w) <= 0.0 {
            return Float::from(0.0);
        }

        if abs_tan_theta == 0.0 {
            return Float::from(1.0);
        }

        let alpha = projected_roughness(w, self.alpha_x, self.alpha_y);

        let a = 1.0 / (alpha * abs_tan_theta);

        if a >= 1.6 {
            return Float::from(1.0);
        }

        let a_sqr = a * a;
        (3.535 * a + 2.181 * a_sqr) / (1.0 + 2.276 * a + 2.577 * a_sqr)
    }

    fn isotropic(&self) -> bool {
        (self.alpha_x - self.alpha_y).abs() < EPSILON
    }

    fn anisotropic(&self) -> bool {
        (self.alpha_x - self.alpha_y).abs() > EPSILON
    }

    fn roughness(&self) -> Vector2f {
        Vector2f::new(self.alpha_x, self.alpha_y)
    }
}

impl GgxDistribution {
    /// Creates a new microfacet model for a GGX distribution with roughness (alpha_x,alpha_y)
    pub fn new(alpha_x: Float, alpha_y: Float) -> Self {
        GgxDistribution { alpha_x, alpha_y }
    }
}

/**
 *  A GGX (a.k.a Trowbridge-Reitz) microfacet distribution implementation adapted from  
 *  "Importance Sampling Microfacet-Based BSDFs using the Distribution
 *  of Visible Normals, Eric Heitz and Eugene d'Eon, EGSR 2014" and
 *  "Sampling the GGX Distribution of Visible Normals, Eric Heitz, JCGT 2018"
*/
impl MicrofacetDistInterface for GgxDistribution {
    fn eval(&self, m: &Normal3f) -> Float {
        if Frame::cos_theta(m) <= 0.0 {
            return Float::from(0.0);
        }

        let cos_theta_sqr = Frame::cos_theta(m) * Frame::cos_theta(m);
        let beckmann_exp = ((m.x * m.x) / (self.alpha_x * self.alpha_x)
            + (m.y * m.y) / (self.alpha_y * self.alpha_y))
            / cos_theta_sqr;

        let root = (1.0 + beckmann_exp) * cos_theta_sqr;
        1.0 / (PI * self.alpha_x * self.alpha_y * root * root)
    }

    fn sample_naive(&self, sample: Vector2f) -> Normal3f {
        let (sin_phi_m, cos_phi_m);
        let alpha_sqr;

        if self.isotropic() {
            sin_phi_m = (2.0 * PI * sample.y).sin();
            cos_phi_m = (2.0 * PI * sample.y).cos();

            alpha_sqr = self.alpha_x * self.alpha_x;
        } else {
            let phi_m = (self.alpha_x / self.alpha_y * (PI + 2.0 * PI * sample.y).tan()).atan()
                + PI * (2.0 * sample.y + 0.5).floor();
            sin_phi_m = phi_m.sin();
            cos_phi_m = phi_m.cos();

            let cos_scale = cos_phi_m / self.alpha_x;
            let sin_scale = sin_phi_m / self.alpha_y;
            alpha_sqr = 1.0 / (cos_scale * cos_scale + sin_scale * sin_scale);
        }

        let tan_theta_m_sqr = alpha_sqr * sample.x / (1.0 - sample.x);
        let cos_theta_m = 1.0 / (1.0 + tan_theta_m_sqr).sqrt();
        let sin_theta_m = (1.0 - cos_theta_m * cos_theta_m).max(0.0).sqrt();

        Normal3f::new(
            sin_theta_m * cos_phi_m,
            sin_theta_m * sin_phi_m,
            cos_theta_m,
        )
    }

    fn sample(&self, wi: &Vector3f, sample: Vector2f) -> Normal3f {
        // Step 1: transforming the view direction to the hemisphere configuration
        let vh: Vector3f =
            Vector3f::new(self.alpha_x * wi.x, self.alpha_y * wi.y, wi.z).normalize();
        // Step 2: orthonormal basis (with special case if cross product is zero)
        let lensq = vh.x * vh.x + vh.y * vh.y;
        let t1_vec: Vector3f = if lensq > 0.0 {
            Vector3f::new(-vh.y, vh.x, 0.0.into()) * 1.0 / lensq.sqrt()
        } else {
            Vector3f::new(1.0, 0.0, 0.0)
        };
        let t2_vec: Vector3f = vh.cross(&t1_vec);
        // Step 3: parameterization of the projected area
        let r = sample.x.sqrt();
        let phi = 2.0 * PI * sample.y;
        let t1 = r * phi.cos();
        let mut t2 = r * phi.sin();
        let s = 0.5 * (1.0 + vh.z);
        t2 = (1.0 - s) * (1.0 - t1 * t1).sqrt() + s * t2;
        // Step 4: reprojection onto hemisphere
        let n_h: Normal3f =
            t1 * t1_vec + t2 * t2_vec + (((1.0 - t1 * t1 - t2 * t2).max(0.0)).sqrt() * vh);
        // Step 5: transforming the normal back to the ellipsoid configuration
        Normal3f::new(self.alpha_x * n_h.x, self.alpha_y * n_h.y, (n_h.z).max(0.0)).normalize()
    }

    fn smith_g1(&self, w: &Vector3f, m: &Vector3f) -> Float {
        let abs_tan_theta = Frame::tan_theta(w).abs();

        // we check the sign or if one is zero
        if m.dot(w) * Frame::cos_theta(w) <= 0.0 {
            return Float::from(0.0);
        }

        if abs_tan_theta == 0.0 {
            return Float::from(1.0);
        }

        let alpha = projected_roughness(w, self.alpha_x, self.alpha_y);

        let root = alpha * abs_tan_theta;
        2.0 / (1.0 + Float::from(1.0).hypot(root))
    }

    fn isotropic(&self) -> bool {
        (self.alpha_x - self.alpha_y).abs() < EPSILON
    }

    fn anisotropic(&self) -> bool {
        (self.alpha_x - self.alpha_y).abs() > EPSILON
    }

    fn roughness(&self) -> Vector2f {
        Vector2f::new(self.alpha_x, self.alpha_y)
    }
}

/// Helper to safely parse microfacet distributions
impl<'de> serde::Deserialize<'de> for MicrofacetDistType {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        match toml::Value::deserialize(deserializer)? {
            toml::Value::String(value) => match value.to_ascii_lowercase().as_ref() {
                "ggx" => Ok(MicrofacetDistType::Ggx),
                "beckmann" => Ok(MicrofacetDistType::Beckmann),
                _ => Err(serde::de::Error::custom(
                    "MicrofacetDistType : expected one of 'ggx' or 'beckmann'",
                )),
            },
            _ => Err(serde::de::Error::custom(
                "MicrofacetDistType : expected one of 'ggx' or 'beckmann'",
            )),
        }
    }
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;
    use crate::{
        base::configparsing::{ui::ConfigurableUi, TnkiConfigId},
        scene::SceneEdit,
    };
    use std::collections::HashMap;

    impl ConfigurableUi for MicrofacetDistType {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::Context,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            let current = self.clone();
            let mut selected = self.clone();

            ui.label("Microfacet distribution");
            egui::ComboBox::from_id_source("Microfacet Distribution")
                .selected_text(format!("{:?}", selected))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut selected, MicrofacetDistType::Ggx, "Ggx");
                    ui.selectable_value(&mut selected, MicrofacetDistType::Beckmann, "Beckmann");
                });

            if current != selected {
                update_parent = true;
                *self = selected;
            }

            update_parent
        }
    }
}
