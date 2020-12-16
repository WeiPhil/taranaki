use super::{BsdfPlugin, BsdfRecord};
use crate::gen_struct_config;
use crate::utils::{vector::*, Float};
use std::fmt::Display;

/// A null BSDF which acts as noop on the incoming ray.
/// This can be usefull in some situations where boundaries have no interaction effect
#[derive(Debug)]
pub struct Null;

gen_struct_config!(NullConfig for Null);

impl BsdfPlugin for Null {
    fn sample(&self, bsdf_rec: &mut BsdfRecord, _sample: Vector2f) -> Color3f {
        bsdf_rec.wo = Some(-bsdf_rec.its.wi);
        Color3f::new(1.0, 1.0, 1.0)
    }

    fn sample_and_pdf(&self, bsdf_rec: &mut BsdfRecord, _sample: Vector2f) -> (Color3f, Float) {
        bsdf_rec.wo = Some(-bsdf_rec.its.wi);
        (Color3f::new(1.0, 1.0, 1.0), 1.0)
    }

    fn eval(&self, _bsdf_rec: &BsdfRecord) -> Color3f {
        Color3f::new(1.0, 1.0, 1.0)
    }

    fn pdf(&self, _bsdf_rec: &BsdfRecord) -> Float {
        1.0
    }
}

/// Printing Null
impl Display for Null {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "Null []")
    }
}
