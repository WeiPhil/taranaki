use super::TexturePlugin;
use crate::base::{
    bitmap::BitmapStorage,
    spectrum::{FromRGB, Spectrum},
    vector::*,
};
use crate::gen_struct_config;
use std::fmt::Debug;

/// A constant spectrum texture
#[derive(Clone)]
pub struct Constant {
    constant_bitmap: BitmapStorage,
}

gen_struct_config!(ConstantConfig for Constant, {
    color: Color3f where "default_color" = Color3f::repeat(0.5),
});

impl Constant {
    /// Create a new constant texture with the given color
    pub fn new(config: ConstantConfig) -> Constant {
        let constant_bitmap = BitmapStorage::new_spectrum(
            vec![Spectrum::from_rgb(&config.color)],
            Vector2s::new(1, 1),
        );
        Constant { constant_bitmap }
    }
}

impl TexturePlugin for Constant {
    fn eval(&self, _uv: &Point2f) -> Spectrum {
        self.constant_bitmap.spectrum_at(0, 0)
    }

    fn eval_float3(&self, _uv: &Point2f) -> Vector3f {
        self.constant_bitmap.float3_at(0, 0)
    }

    fn mean(&self) -> Spectrum {
        self.constant_bitmap.spectrum_at(0, 0)
    }
}

impl Debug for Constant {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ConstantTexture")
            .field("value", &self.constant_bitmap.data())
            .finish()
    }
}
