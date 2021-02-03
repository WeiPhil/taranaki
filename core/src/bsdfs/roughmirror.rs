use super::BsdfPlugin;
use crate::gen_struct_config;
use crate::{
    base::records::{BsdfComponent, BsdfRecord},
    base::{vector::*, Float},
};
use std::fmt::Debug;

pub struct RoughMirror {
    albedo: Color3f,
    fuzziness: Float,
}

gen_struct_config!(RoughMirrorConfig for RoughMirror, {
    albedo: Color3f where "default_albedo" = Color3f::default(),
    fuzziness: Float where "default_fuzziness" = 1.0
});

impl RoughMirror {
    pub fn new(config: RoughMirrorConfig) -> RoughMirror {
        RoughMirror {
            albedo: config.albedo,
            fuzziness: config.fuzziness,
        }
    }
}

impl RoughMirror {
    /// Reflects a directions in local coordinates
    #[inline(always)]
    fn _reflect(w: &Vector3f) -> Vector3f {
        Vector3f::new(-w.x, -w.y, w.z)
    }
}

impl BsdfPlugin for RoughMirror {
    fn sample(&self, _bsdf_rec: &mut BsdfRecord, _sample: Vector2f) -> Color3f {
        todo!()
    }

    fn eval(&self, _bsdf_rec: &BsdfRecord) -> Color3f {
        todo!()
    }

    fn pdf(&self, _bsdf_rec: &BsdfRecord) -> Float {
        todo!()
    }

    fn sample_and_pdf(&self, _bsdf_rec: &mut BsdfRecord, _sample: Vector2f) -> (Color3f, Float) {
        todo!()
    }

    fn components(&self) -> BsdfComponent {
        BsdfComponent::GLOSSY_REFLECTION
    }
}

impl Debug for RoughMirror {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "RoughMirror [ albedo = {:?}
            fuzziness = {} ]",
            self.albedo.as_slice(),
            self.fuzziness,
        )
    }
}
