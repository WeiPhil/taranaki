use super::{Bsdf, BsdfConfig, BsdfPlugin, DiffuseConfig};

use crate::{
    base::records::{BsdfComponent, BsdfRecord},
    base::{frame::Frame, vector::*, Float},
    gen_struct_config,
};
use std::{fmt::Debug, sync::Arc};

/// The bumpmap bsdf does no
pub struct DoubleSided {
    /// The nested bsdf that will be evaluated when hitting the front
    bsdf: Arc<Bsdf>,
    /// The nested bsdf that will be evaluated when hitting the back
    /// If none specified it will use the front one by default
    bsdf_back: Arc<Bsdf>,
}

gen_struct_config!(DoubleSidedConfig for DoubleSided, {
    bsdf: Box<BsdfConfig> where "default_bsdf" = Box::new(BsdfConfig::from(DiffuseConfig::default())),
    bsdf_back: Option<Box<BsdfConfig>> where "default_bsdf_back" = None,
});

impl DoubleSided {
    /// Create a new constant texture with the given color
    pub fn new(config: DoubleSidedConfig) -> DoubleSided {
        // TODO : check no transmission in materials
        let bsdf = Arc::new(Bsdf::from(*config.bsdf));
        let bsdf_back = if let Some(config_bsdf_back) = config.bsdf_back {
            Arc::new(Bsdf::from(*config_bsdf_back))
        } else {
            bsdf.clone()
        };
        DoubleSided { bsdf, bsdf_back }
    }
}

impl BsdfPlugin for DoubleSided {
    fn sample(&self, bsdf_rec: &mut BsdfRecord, sample: Vector2f) -> Color3f {
        if Frame::cos_theta(&bsdf_rec.wi) > 0.0 {
            self.bsdf.sample(bsdf_rec, sample)
        } else {
            // flip the ingoing direction to simulate a front-like material
            bsdf_rec.wi.z = -bsdf_rec.wi.z;
            let sampled = self.bsdf_back.sample(bsdf_rec, sample);

            // Revert the directions sampled
            bsdf_rec.wi.z = -bsdf_rec.wi.z;
            bsdf_rec.wo = bsdf_rec
                .wo
                .and_then(|wo| Some(Vector3f::new(wo.x, wo.y, -wo.z)));
            sampled
        }
    }

    fn eval(&self, bsdf_rec: &BsdfRecord) -> Color3f {
        if Frame::cos_theta(&bsdf_rec.wi) > 0.0 {
            self.bsdf.eval(bsdf_rec)
        } else {
            let mut bsdf_rec = bsdf_rec.clone();

            // Revert the directions sampled
            bsdf_rec.wi.z = -bsdf_rec.wi.z;
            bsdf_rec.wo = bsdf_rec
                .wo
                .and_then(|wo| Some(Vector3f::new(wo.x, wo.y, -wo.z)));

            self.bsdf_back.eval(&bsdf_rec)
        }
    }

    fn pdf(&self, bsdf_rec: &BsdfRecord) -> Float {
        if Frame::cos_theta(&bsdf_rec.wi) > 0.0 {
            self.bsdf.pdf(bsdf_rec)
        } else {
            let mut bsdf_rec = bsdf_rec.clone();

            // Revert the directions sampled
            bsdf_rec.wi.z = -bsdf_rec.wi.z;
            bsdf_rec.wo = bsdf_rec
                .wo
                .and_then(|wo| Some(Vector3f::new(wo.x, wo.y, -wo.z)));

            self.bsdf_back.pdf(&bsdf_rec)
        }
    }

    fn sample_and_pdf(&self, _bsdf_rec: &mut BsdfRecord, _sample: Vector2f) -> (Color3f, Float) {
        todo!()
    }

    fn components(&self) -> BsdfComponent {
        self.bsdf.components() & self.bsdf_back.components()
    }
}

impl Debug for DoubleSided {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "DoubleSided [
            bsdf_front : {:?},
            bsdf_back : {:?}
        ]",
            self.bsdf, self.bsdf_back
        )
    }
}
