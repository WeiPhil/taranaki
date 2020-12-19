use super::{EmitterDirectRecord, EmitterPlugin};
use crate::textures::ConstantTextureConfig;
use crate::textures::TextureConfig;
use crate::utils::parsing::from_texture_or_array;
use crate::{
    gen_struct_config,
    textures::{Texture, TexturePlugin},
    utils::vector::*,
    utils::Float,
};
use std::fmt::Display;

/// A constant emitter
#[derive(Debug, Clone)]
pub struct Constant {
    intensity: Texture,
}

gen_struct_config!(ConstantConfig for Constant, {
    #[serde(deserialize_with = "from_texture_or_array")]
    intensity: TextureConfig = TextureConfig::Constant(ConstantTextureConfig::default())
});

impl Constant {
    /// Create a new constant emitter with the given color
    pub fn new(config: ConstantConfig) -> Constant {
        Constant {
            intensity: config.intensity.into(),
        }
    }

    /// Create a new constant emitter with the given texture
    pub fn from_texture(texture: Texture) -> Constant {
        Constant { intensity: texture }
    }
}

impl EmitterPlugin for Constant {
    fn sample_direct(
        &self,
        emit_direct_rec: &mut EmitterDirectRecord,
        _sample: Vector2f,
    ) -> (Color3f, Float) {
        (
            self.intensity
                .eval(emit_direct_rec.ref_its.uv, emit_direct_rec.ref_its.pos),
            1.0,
        )
    }

    fn eval_direct(&self, emit_direct_rec: &EmitterDirectRecord) -> Color3f {
        self.intensity
            .eval(emit_direct_rec.ref_its.uv, emit_direct_rec.ref_its.pos)
    }

    fn pdf_direct(&self, _emit_direct_rec: &EmitterDirectRecord) -> Float {
        todo!()
    }
}

impl Display for Constant {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "ConstantEmitter [ radiance = {} ]", self.intensity)
    }
}
