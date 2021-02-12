use super::{Bsdf, BsdfConfig, BsdfPlugin, DiffuseConfig};

use crate::{
    base::records::{BsdfComponent, BsdfRecord},
    base::{
        transform::{Transform2, Transform2Config},
        vector::*,
        Float,
    },
    gen_struct_config,
    textures::{CheckerboardTextureConfig, Texture, TextureConfig},
};
use std::{fmt::Debug, sync::Arc};

/// The bumpmap bsdf does no
pub struct NormalMap {
    /// The underlying texture used for displacement
    texture: Texture,
    /// An optional transform to apply to the uv coordinates
    transform: Transform2,
    /// The nested bsdf that will be evaluated
    bsdf: Arc<Bsdf>,
}

gen_struct_config!(NormalMapConfig for NormalMap, {
    texture: TextureConfig where "default_texture" = TextureConfig::from(CheckerboardTextureConfig::default()),
    bsdf: Box<BsdfConfig> where "default_bsdf" = Box::new(BsdfConfig::from(DiffuseConfig::default())),
    transform: Transform2Config where "default_transform" = Transform2Config::default(),
});

impl NormalMap {
    /// Create a new constant texture with the given color
    pub fn new(config: NormalMapConfig) -> NormalMap {
        NormalMap {
            texture: config.texture.into(),
            bsdf: Arc::new(Bsdf::from(*config.bsdf)),
            transform: config.transform.into(),
        }
    }
}

impl BsdfPlugin for NormalMap {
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

impl Debug for NormalMap {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "NormalMap [
            bsdf : {:?},
            transform : {:?}
            texture : {:?}
        ]",
            self.bsdf, self.transform, self.texture
        )
    }
}
