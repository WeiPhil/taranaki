use super::BsdfPlugin;
use crate::{
    base::records::{BsdfLobe, BsdfRecord},
    base::{frame::Frame, optics::*, vector::*, Float},
    gen_struct_config,
};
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
    fn sample(&self, bsdf_rec: &mut BsdfRecord, sample: Vector2f) -> Color3f {
        let cos_theta_i = Frame::cos_theta(&bsdf_rec.wi);

        // Compute the fresnel to know if we should sample a reflection or a refraction
        let (cos_theta_t, fresnel) = fresnel(cos_theta_i, self.eta, self.inv_eta);

        if sample.x <= fresnel {
            // sampling a reflection

            bsdf_rec.wo = Some(reflect(&bsdf_rec.wi));
            bsdf_rec.sampled_lobe = BsdfLobe::DIRAC_REFLECTION;
            bsdf_rec.eta = 1.0;
            Color3f::new(1.0, 1.0, 1.0)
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

            Color3f::new(1.0, 1.0, 1.0) * compression * compression
        }
    }

    fn eval(&self, _bsdf_rec: &BsdfRecord) -> Color3f {
        // TODO : allow the eval to be evaluated correctly only if very close to the perfectly specular direction
        Color3f::repeat(1.0)
    }

    fn pdf(&self, _bsdf_rec: &BsdfRecord) -> Float {
        // TODO : allow the pdf to be evaluated if very close to the perfectly specular direction
        // The probability of sampling a dirac distribution is 0
        0.0
    }

    fn sample_and_pdf(&self, bsdf_rec: &mut BsdfRecord, sample: Vector2f) -> (Color3f, Float) {
        (self.sample(bsdf_rec, sample), 1.0)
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
