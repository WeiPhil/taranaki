use super::BsdfPlugin;

use crate::{
    base::records::{BsdfLobe, BsdfRecord, Measure},
    base::{
        frame::Frame,
        optics::{fresnel_complex_exact, reflect},
        spectrum::{Spectrum, SpectrumConversions, Zero},
        vector::*,
        Float,
    },
    gen_struct_config,
};
use std::fmt::Debug;
pub struct Conductor {
    /// Relative index of refraction eta = n_t / n_i
    eta: Spectrum,
    /// Extinction coefficient kappa = k_t / n_i
    kappa: Spectrum,
}

gen_struct_config!(ConductorConfig for Conductor, {
    /// Relative index of refraction
    eta : Color3f where "default_eta" = Color3f::zeros(),
    /// Extinction coefficient
    kappa : Color3f where "default_kappa" = Color3f::new(1.0,1.0,1.0),
});

impl Conductor {
    pub fn new(config: ConductorConfig) -> Conductor {
        Conductor {
            eta: Spectrum::from_rgb(&config.eta),
            kappa: Spectrum::from_rgb(&config.kappa),
        }
    }
}

impl BsdfPlugin for Conductor {
    fn sample(&self, bsdf_rec: &mut BsdfRecord, _sample: Vector2f) -> Spectrum {
        // Check that we are on the correct side of the hemisphere
        if Frame::cos_theta(&bsdf_rec.wi) <= 0.0 {
            Spectrum::zero()
        } else {
            bsdf_rec.wo = Some(reflect(&bsdf_rec.wi));
            bsdf_rec.sampled_lobe = BsdfLobe::DIRAC_REFLECTION;
            bsdf_rec.eta = 1.0;
            fresnel_complex_exact(Frame::cos_theta(&bsdf_rec.wi), &self.eta, &self.kappa)
        }
    }

    fn eval(&self, bsdf_rec: &BsdfRecord) -> Spectrum {
        if let Some(wo) = &bsdf_rec.wo {
            // The evaluation can only be non-zero if we explicitely requested for the discrete measure
            if bsdf_rec.measure != Measure::Dirac
                || Frame::cos_theta(&bsdf_rec.wi) <= 0.0
                || Frame::cos_theta(&wo) <= 0.0
                || (reflect(&bsdf_rec.wi).dot(&wo) - 1.0).abs() > 1e-3
            {
                Spectrum::zero()
            } else {
                fresnel_complex_exact(Frame::cos_theta(&bsdf_rec.wi), &self.eta, &self.kappa)
            }
        } else {
            panic!("Cannot evaluate the material for an unkown outgoing direction")
        }
    }

    fn pdf(&self, bsdf_rec: &BsdfRecord) -> Float {
        if let Some(wo) = &bsdf_rec.wo {
            // The pdf can only be non-zero if we explicitely requested for the discrete measure
            if bsdf_rec.measure != Measure::Dirac
                || Frame::cos_theta(&bsdf_rec.wi) <= 0.0
                || Frame::cos_theta(&wo) <= 0.0
                || (reflect(&bsdf_rec.wi).dot(&wo) - 1.0).abs() > 1e-3
            {
                0.0
            } else {
                1.0
            }
        } else {
            panic!("Cannot evaluate the material for an unkown outgoing direction")
        }
    }

    fn sample_and_pdf(&self, bsdf_rec: &mut BsdfRecord, _sample: Vector2f) -> (Spectrum, Float) {
        // Check that we are on the correct side of the hemisphere
        if Frame::cos_theta(&bsdf_rec.wi) <= 0.0 {
            (Spectrum::zero(), 0.0)
        } else {
            bsdf_rec.wo = Some(reflect(&bsdf_rec.wi));
            bsdf_rec.sampled_lobe = BsdfLobe::DIRAC_REFLECTION;
            bsdf_rec.eta = 1.0;
            (
                fresnel_complex_exact(Frame::cos_theta(&bsdf_rec.wi), &self.eta, &self.kappa),
                1.0,
            )
        }
    }

    fn lobes(&self) -> BsdfLobe {
        BsdfLobe::DIRAC_REFLECTION | BsdfLobe::FRONT_SIDE
    }
}

impl Debug for Conductor {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "Conductor [ eta : {:?} , kappa : {:?}]",
            self.eta, self.kappa
        )
    }
}
