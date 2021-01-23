use crate::textures::TextureConfig;
use crate::utils::parsing::from_texture_or_array;
use crate::{
    emitters::EmitterPlugin, gen_struct_config, records::EmitterDirectRecord, textures::Texture,
    utils::vector::*, utils::Float,
};
use std::fmt::Debug;

/// A constant emitter
#[derive(Clone)]
pub struct Constant {
    intensity: Texture,
}

gen_struct_config!(ConstantConfig for Constant, {
    #[serde(deserialize_with = "from_texture_or_array")]
    intensity: TextureConfig where "default_intensity" = TextureConfig::from(Color3f::new(1.0,1.0,1.0))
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
    fn eval(&self, _emit_pos_rec: &crate::records::PositionRecord, _dir: &Vector3f) -> Color3f {
        todo!()
    }

    fn sample_direct(&self, _rec: &mut EmitterDirectRecord, _sample: Vector2f) -> Color3f {
        todo!()
    }

    fn pdf_direct(&self, _emit_direct_rec: &EmitterDirectRecord) -> Float {
        todo!()
    }
}

impl Debug for Constant {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "ConstantEmitter [ radiance = {:?} ]", self.intensity)
    }
}
