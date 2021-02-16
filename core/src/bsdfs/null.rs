use super::BsdfPlugin;

use crate::{
    base::records::{BsdfLobe, BsdfRecord, Measure},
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
        bsdf_rec.sampled_lobe = BsdfLobe::NULL;
        bsdf_rec.eta = 1.0;
        Color3f::repeat(1.0)
    }

    fn eval(&self, bsdf_rec: &BsdfRecord) -> Color3f {
        if bsdf_rec.measure != Measure::Discrete{
            Color3f::zeros()
        }else{
            Color3f::repeat(1.0)  
        }
        
    }

    fn pdf(&self, bsdf_rec: &BsdfRecord) -> Float {
        if bsdf_rec.measure != Measure::Discrete{
            0.0
        }else{
            1.0
        }
    }

    fn sample_and_pdf(&self, bsdf_rec: &mut BsdfRecord, _sample: Vector2f) -> (Color3f, Float) {
        bsdf_rec.wo = Some(-bsdf_rec.its.wi);
        bsdf_rec.sampled_lobe = BsdfLobe::NULL;
        (Color3f::new(1.0, 1.0, 1.0), 1.0)
    }

    fn lobes(&self) -> BsdfLobe {
        BsdfLobe::NULL
    }
}

impl Debug for Null {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "Null []")
    }
}
