use super::EmitterPlugin;
use crate::{
    core::{
        hittable::HitRecord,
        textures::{ConstantTexture, Texture, TexturePlugin},
    },
    utils::vector::*,
};
use std::fmt::Display;

/// A constant emitter
#[derive(Debug)]
pub struct Constant {
    radiance: Texture,
}

impl Constant {
    /// Create a new constant emitter with the given color
    pub fn new(radiance: Color3f) -> Constant {
        Constant {
            radiance: Texture::Constant(ConstantTexture::new(radiance)),
        }
    }

    /// Create a new constant emitter with the given texture
    pub fn from_texture(texture: Texture) -> Constant {
        Constant { radiance: texture }
    }
}

impl EmitterPlugin for Constant {
    fn eval(&self, rec: &HitRecord) -> Color3f {
        self.radiance.eval(rec.uv, rec.p)
    }
}

/// Printing Diffuse
impl Display for Constant {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "ConstantEmitter [ radiance = {} ]", self.radiance)
    }
}
