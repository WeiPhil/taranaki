use super::{Bsdf, BsdfConfig, BsdfPlugin, DiffuseConfig};

use crate::{
    base::bitmap::Bitmap as BitmapStorage,
    base::records::{BsdfComponent, BsdfRecord},
    base::{
        transform::{Transform2, Transform2Config},
        vector::*,
        Float,
    },
    gen_struct_config,
};
use std::{fmt::Debug, path::PathBuf, sync::Arc};

/// The bumpmap bsdf does no
pub struct Normalmap {
    /// The underlying data representing the bumpmap
    bitmap: BitmapStorage,
    /// An optional transform to apply to the uv coordinates
    transform: Transform2,
    /// The nested bsdf that will be evaluated
    bsdf: Arc<Bsdf>,
}

gen_struct_config!(NormalmapConfig for Normalmap, {
    filename: PathBuf where "default_filename" = PathBuf::new(),
    bsdf: BsdfConfig where "default_bsdf" = BsdfConfig::from(DiffuseConfig::default()),
    transform: Transform2Config where "default_transform" = Transform2Config::default(),
});

impl Normalmap {
    /// Create a new constant texture with the given color
    pub fn new(config: NormalmapConfig) -> Normalmap {
        let bitmap = BitmapStorage::from_file(&config.filename);
        // let mean = bitmap.compute_mean();

        Normalmap {
            bitmap,
            bsdf: Arc::new(config.bsdf.into()),
            transform: config.transform.into(),
        }
    }

    pub fn storage(&self) -> &BitmapStorage {
        &self.bitmap
    }
}

impl BsdfPlugin for Normalmap {
    fn sample(&self, bsdf_rec: &mut BsdfRecord, sample: Vector2f) -> Color3f {
        self.bsdf.sample(bsdf_rec, sample)
    }

    fn eval(&self, bsdf_rec: &BsdfRecord) -> Color3f {
        self.bsdf.eval(bsdf_rec)
    }

    fn pdf(&self, bsdf_rec: &BsdfRecord) -> Float {
        self.bsdf.pdf(bsdf_rec)
    }

    fn sample_and_pdf(&self, bsdf_rec: &mut BsdfRecord, sample: Vector2f) -> (Color3f, Float) {
        self.bsdf.sample_and_pdf(bsdf_rec, sample)
    }

    fn components(&self) -> BsdfComponent {
        self.bsdf.components()
    }
}

impl Debug for Normalmap {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "Normalmap [
            bsdf : {:?},
            transform : {:?}
            data : {:?}
        ]",
            self.bsdf, self.transform, self.bitmap
        )
    }
}
