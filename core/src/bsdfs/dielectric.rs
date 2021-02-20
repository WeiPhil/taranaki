use super::BsdfPlugin;
use crate::base::{
    frame::Frame,
    optics::*,
    records::{BsdfLobe, BsdfRecord, Measure},
    spectrum::{Spectrum, Zero},
    vector::*,
    Float,
};
use crate::gen_struct_config;
use std::fmt::Debug;

pub struct Dielectric {
    /// The relative index of refraction
    eta: Float,
    /// Inverse of the relative index of refraction
    inv_eta: Float,
}

gen_struct_config!(DielectricConfig for Dielectric, {
    // Extorior medium index of refraction, default = air
    ext_ior : Float where "default_ext_ior" = 1.000277 ,
    // Interior medium index of refraction, default = BK7 borosilicate optical glass
    int_ior : Float where "default_int_ior" = 1.5046 ,
});

impl Dielectric {
    pub fn new(config: DielectricConfig) -> Dielectric {
        let eta = config.int_ior / config.ext_ior;

        Dielectric {
            eta,
            inv_eta: 1.0 / eta,
        }
    }
}

impl BsdfPlugin for Dielectric {
    fn sample(&self, bsdf_rec: &mut BsdfRecord, sample: Vector2f) -> Spectrum {
        // Compute the fresnel to know if we should sample a reflection or a refraction
        let (cos_theta_t, fresnel) =
            fresnel(Frame::cos_theta(&bsdf_rec.wi), self.eta, self.inv_eta);

        if sample.x <= fresnel {
            // sampling a reflection

            bsdf_rec.wo = Some(reflect(&bsdf_rec.wi));
            bsdf_rec.sampled_lobe = BsdfLobe::DIRAC_REFLECTION;
            bsdf_rec.eta = 1.0;
            Spectrum::repeat(1.0)
        } else {
            // sampling a refraction

            bsdf_rec.wo = Some(refract(&bsdf_rec.wi, cos_theta_t, self.eta, self.inv_eta));
            bsdf_rec.sampled_lobe = BsdfLobe::DIRAC_TRANSMISSION;

            /*
             *  When a transmission occurs we need to rescale the radiance to take into
             *  account the solid angle compression. This usually cancels out along a path
             *  but can lead to small errors in certain setups.
             *  TODO: only apply the compression for radiance, i.e. not for importance when light tracing
             */
            let compression;
            if cos_theta_t < 0.0 {
                bsdf_rec.eta = self.eta;
                compression = self.inv_eta;
            } else {
                bsdf_rec.eta = self.inv_eta;
                compression = self.eta;
            };

            Spectrum::repeat(compression * compression)
        }
    }

    fn eval(&self, bsdf_rec: &BsdfRecord) -> Spectrum {
        if let Some(wo) = &bsdf_rec.wo {
            // The evaluation can only be non-zero if we explicitely requested for the discrete measure
            if bsdf_rec.measure != Measure::Discrete {
                return Spectrum::zero();
            }
            // Compute the fresnel
            let (cos_theta_t, fresnel) =
                fresnel(Frame::cos_theta(&bsdf_rec.wi), self.eta, self.inv_eta);

            // We evaluate the reflection/refraction based on which hemisphere both directions are
            if Frame::cos_theta(&bsdf_rec.wi) * Frame::cos_theta(&wo) >= 0.0 {
                if (reflect(&bsdf_rec.wi).dot(&wo) - 1.0).abs() > 1e-3 {
                    Spectrum::repeat(fresnel)
                } else {
                    Spectrum::zero()
                }
            } else {
                if (refract(&bsdf_rec.wi, cos_theta_t, self.eta, self.inv_eta).dot(&wo) - 1.0).abs()
                    > 1e-3
                {
                    /*
                     *  When a transmission occurs we need to rescale the radiance to take into
                     *  account the solid angle compression. This usually cancels out along a path
                     *  but can lead to small errors in certain setups.
                     *  TODO: only apply the compression for radiance, i.e. not for importance when light tracing
                     */
                    let compression;
                    if cos_theta_t < 0.0 {
                        compression = self.inv_eta;
                    } else {
                        compression = self.eta;
                    };

                    Spectrum::repeat((1.0 - fresnel) * compression * compression)
                } else {
                    Spectrum::zero()
                }
            }
        } else {
            panic!("Cannot evaluate the material for an unkown outgoing direction")
        }
    }

    fn pdf(&self, bsdf_rec: &BsdfRecord) -> Float {
        if let Some(wo) = &bsdf_rec.wo {
            // The pdf can only be non-zero if we explicitely requested for the discrete measure
            if bsdf_rec.measure != Measure::Discrete {
                return 0.0;
            }
            // Compute the fresnel
            let (cos_theta_t, fresnel) =
                fresnel(Frame::cos_theta(&bsdf_rec.wi), self.eta, self.inv_eta);

            // We evaluate the reflection/refraction based on which hemisphere both directions are
            if Frame::cos_theta(&bsdf_rec.wi) * Frame::cos_theta(&wo) >= 0.0 {
                if (reflect(&bsdf_rec.wi).dot(&wo) - 1.0).abs() > 1e-3 {
                    fresnel
                } else {
                    0.0
                }
            } else {
                if (refract(&bsdf_rec.wi, cos_theta_t, self.eta, self.inv_eta).dot(&wo) - 1.0).abs()
                    > 1e-3
                {
                    1.0 - fresnel
                } else {
                    0.0
                }
            }
        } else {
            panic!("Cannot evaluate the material for an unkown outgoing direction")
        }
    }

    fn sample_and_pdf(&self, bsdf_rec: &mut BsdfRecord, sample: Vector2f) -> (Spectrum, Float) {
        // Compute the fresnel to know if we should sample a reflection or a refraction
        let (cos_theta_t, fresnel) =
            fresnel(Frame::cos_theta(&bsdf_rec.wi), self.eta, self.inv_eta);

        if sample.x <= fresnel {
            // sampling a reflection

            bsdf_rec.wo = Some(reflect(&bsdf_rec.wi));
            bsdf_rec.sampled_lobe = BsdfLobe::DIRAC_REFLECTION;
            bsdf_rec.eta = 1.0;
            (Spectrum::repeat(1.0), fresnel)
        } else {
            // sampling a refraction

            bsdf_rec.wo = Some(refract(&bsdf_rec.wi, cos_theta_t, self.eta, self.inv_eta));
            bsdf_rec.sampled_lobe = BsdfLobe::DIRAC_TRANSMISSION;

            /*
             *  When a transmission occurs we need to rescale the radiance to take into
             *  account the solid angle compression. This usually cancels out along a path
             *  but can lead to small errors in certain setups.
             */
            let compression;
            if cos_theta_t < 0.0 {
                bsdf_rec.eta = self.eta;
                compression = self.inv_eta;
            } else {
                bsdf_rec.eta = self.inv_eta;
                compression = self.eta;
            };

            (Spectrum::repeat(compression * compression), 1.0 - fresnel)
        }
    }

    fn lobes(&self) -> BsdfLobe {
        BsdfLobe::DIRAC | BsdfLobe::FRONT_SIDE | BsdfLobe::BACK_SIDE
    }
}

impl Debug for Dielectric {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "Dielectric [ eta = {:?} , inv_eta = {:?}]",
            self.eta, self.inv_eta
        )
    }
}

#[test]
fn test() {
    let vec = Vector3f::new(1.0, 0.0, 0.0);
    let vec2 = Vector3f::new(0.0, 0.0, 1.0);

    println!("{}", -(vec.dot(&vec2)));
    println!("{}", (-vec.dot(&vec2)));
    println!("{}", -vec.dot(&vec2));
}
