use super::BsdfPlugin;

use crate::{
    base::records::{BsdfComponent, BsdfRecord},
    base::{vector::*, Float},
    gen_struct_config,
};
use std::fmt::Debug;

/// A null BSDF which acts as noop on the incoming ray.
/// This can be usefull in some situations where boundaries have no interaction effect
pub struct Null;

gen_struct_config!(NullConfig for Null);

impl BsdfPlugin for Null {
    fn sample(&self, bsdf_rec: &mut BsdfRecord, _sample: Vector2f) -> Color3f {
        bsdf_rec.wo = Some(-bsdf_rec.its.wi);
        bsdf_rec.sampled_component = BsdfComponent::NULL;
        bsdf_rec.eta = 1.0;
        Color3f::new(1.0, 1.0, 1.0)
    }

    fn eval(&self, _bsdf_rec: &BsdfRecord) -> Color3f {
        Color3f::new(1.0, 1.0, 1.0)
    }

    fn pdf(&self, _bsdf_rec: &BsdfRecord) -> Float {
        1.0
    }

    fn sample_and_pdf(&self, bsdf_rec: &mut BsdfRecord, _sample: Vector2f) -> (Color3f, Float) {
        bsdf_rec.wo = Some(-bsdf_rec.its.wi);
        bsdf_rec.sampled_component = BsdfComponent::NULL;
        (Color3f::new(1.0, 1.0, 1.0), 1.0)
    }

    fn components(&self) -> BsdfComponent {
        BsdfComponent::NULL
    }
}

impl Debug for Null {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "Null []")
    }
}
