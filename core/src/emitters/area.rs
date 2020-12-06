use std::fmt::Display;

use super::{EmitterDirectRecord, EmitterPlugin};
use crate::{
    shapes::ItsRecord,
    shapes::Shape,
    textures::{ConstantTexture, Texture, TexturePlugin},
    utils::vector::*,
    utils::Float,
};

#[derive(Debug, Clone)]
pub struct Area {
    radiance: Color3f,
    // shape: &'shape Shape,
}

impl Area {
    /// Create a new area emitter with the given intensity and associated mesh
    // pub fn new(intensity: Color3f, shape: &'shape Shape) -> Area<'shape> {
    pub fn new(radiance: Color3f) -> Area {
        Area { radiance }
    }
}

impl EmitterPlugin for Area {
    fn sample_direct(
        &self,
        emit_direct_rec: &mut EmitterDirectRecord,
        sample: Vector2f,
    ) -> (Color3f, Float) {
        todo!()
    }

    fn eval_direct(&self, emit_direct_rec: &EmitterDirectRecord) -> Color3f {
        todo!()
    }

    fn pdf_direct(&self, emit_direct_rec: &EmitterDirectRecord) -> Float {
        todo!()
    }

    fn shape(&self) -> Option<&Shape> {
        // Some(self.shape)
        todo!()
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
