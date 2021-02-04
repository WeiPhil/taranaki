use super::BsdfPlugin;

use crate::{
    base::records::{BsdfComponent, BsdfRecord},
    base::{
        frame::Frame,
        optics::{fresnel_complex_exact, reflect},
        vector::*,
        Float,
    },
    gen_struct_config,
};
use std::fmt::Debug;
pub struct Conductor {
    /// Relative index of refraction eta = n_t / n_i
    eta: Color3f,
    /// Absorption coefficient kappa = k_t / n_i
    kappa: Color3f,
}

gen_struct_config!(ConductorConfig for Conductor, {
    /// Relative index of refraction
    eta : Color3f where "default_eta" = Color3f::new(1.0,1.0,1.0),
    /// Absorption coefficient
    kappa : Color3f where "default_kappa" = Color3f::zeros(),
});

impl Conductor {
    pub fn new(config: ConductorConfig) -> Conductor {
        Conductor {
            eta: config.eta,
            kappa: config.kappa,
        }
    }
}

impl BsdfPlugin for Conductor {
    fn sample(&self, bsdf_rec: &mut BsdfRecord, _sample: Vector2f) -> Color3f {
        // Check that we are on the correct side of the hemisphere
        if Frame::cos_theta(&bsdf_rec.wi) <= 0.0 {
            return Color3f::zeros();
        }
        bsdf_rec.wo = Some(reflect(&bsdf_rec.wi));
        bsdf_rec.sampled_component = BsdfComponent::DIRAC_REFLECTION;
        bsdf_rec.eta = 1.0;
        fresnel_complex_exact(Frame::cos_theta(&bsdf_rec.wi), &self.eta, &self.kappa)
    }

    fn eval(&self, bsdf_rec: &BsdfRecord) -> Color3f {
        // TODO : allow the eval to be evaluated correctly only if very close to the perfectly specular direction
        fresnel_complex_exact(Frame::cos_theta(&bsdf_rec.wi), &self.eta, &self.kappa)
    }

    fn pdf(&self, _bsdf_rec: &BsdfRecord) -> Float {
        // The probability of sampling a dirac distribution is 0
        0.0
    }

    fn sample_and_pdf(&self, bsdf_rec: &mut BsdfRecord, sample: Vector2f) -> (Color3f, Float) {
        (self.sample(bsdf_rec, sample), 1.0)
    }

    fn components(&self) -> BsdfComponent {
        BsdfComponent::DIRAC_REFLECTION
    }
}

impl Debug for Conductor {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "Conductor [ eta : {} , kappa : {}]",
            self.eta, self.kappa
        )
    }
}
