use super::BsdfPlugin;

use crate::{
    base::records::{BsdfLobe, BsdfRecord, Measure},
    base::{
        configparsing::variants::texture_or_reflectance_spectrum,
        frame::Frame,
        optics::{fresnel_complex_exact, reflect},
        spectrum::{rgb::RgbSpectrumConfig, Spectrum, Zero},
        vector::*,
        Float,
    },
    gen_struct_config,
    textures::{Texture, TextureConfig, TexturePlugin},
};
use std::fmt::Debug;
pub struct Conductor {
    /// Relative index of refraction eta = n_t / n_i
    eta: Texture,
    /// Extinction coefficient kappa = k_t / n_i
    kappa: Texture,
}

gen_struct_config!(ConductorConfig for Conductor, {
    #[serde(deserialize_with = "texture_or_reflectance_spectrum")]
    eta: TextureConfig where "default_eta" = TextureConfig::from(RgbSpectrumConfig::Reflectance{ rgb : Color3f::zeros()}),
    #[serde(deserialize_with = "texture_or_reflectance_spectrum")]
    kappa: TextureConfig where "default_kappa" = TextureConfig::from(RgbSpectrumConfig::Reflectance{ rgb : Color3f::repeat(1.0)}),

});

impl Conductor {
    pub fn new(config: ConductorConfig) -> Conductor {
        Conductor {
            eta: config.eta.into(),
            kappa: config.kappa.into(),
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
            fresnel_complex_exact(
                Frame::cos_theta(&bsdf_rec.wi),
                &self.eta.eval(&bsdf_rec.its),
                &self.kappa.eval(&bsdf_rec.its),
            )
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
                fresnel_complex_exact(
                    Frame::cos_theta(&bsdf_rec.wi),
                    &self.eta.eval(&bsdf_rec.its),
                    &self.kappa.eval(&bsdf_rec.its),
                )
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
                fresnel_complex_exact(
                    Frame::cos_theta(&bsdf_rec.wi),
                    &self.eta.eval(&bsdf_rec.its),
                    &self.kappa.eval(&bsdf_rec.its),
                ),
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
