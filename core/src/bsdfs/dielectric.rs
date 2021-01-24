use super::{BsdfPlugin, BsdfRecord};
use crate::{
    gen_struct_config,
    records::BsdfComponent,
    utils::{
        common::{fresnel_no_swap, reflect},
        frame::Frame,
        vector::*,
        Float,
    },
};
use std::fmt::Debug;
pub struct Dielectric {
    /// Interior medium index of refraction
    int_ior: Float,
    /// Extorior medium index of refraction
    ext_ior: Float,
    /// The relative index of refraction
    eta: Float,
    /// Inverse of the relative index of refraction
    inv_eta: Float,
}

gen_struct_config!(DielectricConfig for Dielectric, {
    ext_ior : Float where "default_ext_ior" = 1.0 ,
    int_ior : Float where "default_int_ior" = 1.5 ,
});

impl Dielectric {
    pub fn new(config: DielectricConfig) -> Dielectric {
        let eta = config.ext_ior / config.int_ior;
        Dielectric {
            int_ior: config.int_ior,
            ext_ior: config.ext_ior,
            eta,
            inv_eta: 1.0 / eta,
        }
    }

    /// Refracts a direction in local coordinates given the transmitted cos(theta) and eta
    #[inline(always)]
    fn refract(&self, w: &Vector3f, cos_theta_t: Float) -> Vector3f {
        let scaling = if cos_theta_t < 0.0 {
            self.inv_eta
        } else {
            self.eta
        };
        Vector3f::new(scaling * -w.x, scaling * -w.y, cos_theta_t)
    }
}

impl BsdfPlugin for Dielectric {
    fn sample(&self, bsdf_rec: &mut BsdfRecord, sample: Vector2f) -> Color3f {
        let cos_theta_i = Frame::cos_theta(&bsdf_rec.wi);

        // Compute the fresnel to know if we should sample a reflection or a refraction
        let (cos_theta_t, fresnel) = fresnel_no_swap(cos_theta_i, self.int_ior, self.ext_ior);

        if sample.x < fresnel {
            // sampling a reflection

            bsdf_rec.wo = Some(reflect(&bsdf_rec.wi));
            bsdf_rec.sampled_component = BsdfComponent::DIRAC_REFLECTION;
        } else {
            // sampling a refraction

            bsdf_rec.wo = Some(self.refract(&bsdf_rec.wi, cos_theta_t));
            bsdf_rec.sampled_component = BsdfComponent::DIRAC_TRANSMISSION;
        }
        Color3f::new(1.0, 1.0, 1.0)
    }

    fn eval(&self, _bsdf_rec: &BsdfRecord) -> Color3f {
        // No energy loss
        Color3f::new(1.0, 1.0, 1.0)
    }

    fn pdf(&self, _bsdf_rec: &BsdfRecord) -> Float {
        // The probability of sampling a dirac distribution is 0
        0.0
    }

    fn sample_and_pdf(&self, bsdf_rec: &mut BsdfRecord, sample: Vector2f) -> (Color3f, Float) {
        (self.sample(bsdf_rec, sample), 1.0)
    }

    fn components(&self) -> BsdfComponent {
        BsdfComponent::DIRAC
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
