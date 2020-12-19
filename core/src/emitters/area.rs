use crate::textures::ConstantTextureConfig;
use crate::textures::TextureConfig;
use crate::utils::parsing::from_texture_or_array;
use std::{
    fmt::Display,
    sync::{Arc, Weak},
};

use super::{EmitterDirectRecord, EmitterPlugin};
use crate::{gen_struct_config, shapes::Shape, textures::Texture, utils::vector::*, utils::Float};

#[derive(Debug, Clone)]
pub struct Area {
    radiance: Texture,
    shape: Option<Arc<Shape>>,
}

gen_struct_config!(AreaConfig for Area, {
    #[serde(deserialize_with = "from_texture_or_array")]
    radiance: TextureConfig = TextureConfig::Constant(ConstantTextureConfig::default())
});

impl Area {
    /// Create a new area emitter with the given intensity and associated mesh
    pub fn new(config: AreaConfig) -> Area {
        Area {
            radiance: config.radiance.into(),
            shape: None,
        }
    }
}

impl EmitterPlugin for Area {
    fn sample_direct(
        &self,
        _emit_direct_rec: &mut EmitterDirectRecord,
        _sample: Vector2f,
    ) -> (Color3f, Float) {
        todo!()
    }

    fn eval_direct(&self, _emit_direct_rec: &EmitterDirectRecord) -> Color3f {
        todo!()
    }

    fn pdf_direct(&self, _emit_direct_rec: &EmitterDirectRecord) -> Float {
        todo!()
    }

    fn shape(&self) -> Option<&Arc<Shape>> {
        self.shape.as_ref()
    }
}

impl Display for Area {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "ConstantEmitter [ radiance = {} ]",
            //shape = {}]",
            self.radiance, //self.shape
        )
    }
}
