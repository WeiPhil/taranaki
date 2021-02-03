use super::BsdfPlugin;

use crate::{
    base::records::{BsdfComponent, BsdfRecord},
    base::{frame::Frame, optics::reflect, vector::*, Float},
    gen_struct_config,
};
use std::fmt::Debug;
pub struct Mirror;

gen_struct_config!(MirrorConfig for Mirror);

impl Mirror {
    pub fn new(_: MirrorConfig) -> Mirror {
        Mirror
    }
}

impl BsdfPlugin for Mirror {
    fn sample(&self, bsdf_rec: &mut BsdfRecord, _sample: Vector2f) -> Color3f {
        if Frame::cos_theta(&bsdf_rec.wi) <= 0.0 {
            return Color3f::zeros();
        }
        bsdf_rec.wo = Some(reflect(&bsdf_rec.wi));
        bsdf_rec.sampled_component = BsdfComponent::DIRAC_REFLECTION;
        bsdf_rec.eta = 1.0;
        Color3f::new(1.0, 1.0, 1.0)
    }

    fn eval(&self, _bsdf_rec: &BsdfRecord) -> Color3f {
        // Disrete BSDFs evaluate to 0 in Taranaki
        Color3f::zeros()
    }

    fn pdf(&self, _bsdf_rec: &BsdfRecord) -> Float {
        // The probability of sampling a discrete BSDF is always 0
        0.0
    }

    fn sample_and_pdf(&self, bsdf_rec: &mut BsdfRecord, sample: Vector2f) -> (Color3f, Float) {
        // When sampling a discrete BSDF the probabilty of getting that direction is 1
        (self.sample(bsdf_rec, sample), 1.0)
    }

    fn components(&self) -> BsdfComponent {
        BsdfComponent::DIRAC_REFLECTION
    }
}

impl Debug for Mirror {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "Mirror []",)
    }
}
