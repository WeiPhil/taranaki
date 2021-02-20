use super::TexturePlugin;
use crate::base::{
    spectrum::{FromRGB, Spectrum},
    vector::*,
};
use crate::gen_struct_config;
use std::fmt::Debug;

/// A constant texture
#[derive(Clone)]
pub struct Constant {
    color: Color3f,
}

gen_struct_config!(ConstantConfig for Constant, { color: Color3f where "default_color" = Color3f::new(0.5,0.5,0.5) });

impl Constant {
    /// Create a new constant texture with the given color
    pub fn new(config: ConstantConfig) -> Constant {
        Constant {
            color: config.color,
        }
    }
}

impl TexturePlugin for Constant {
    fn eval(&self, _uv: &Point2f) -> Spectrum {
        Spectrum::from_rgb(&self.color)
    }

    fn eval_vector3f(&self, _uv: &Point2f) -> Vector3f {
        self.color
    }

    fn mean(&self) -> Spectrum {
        Spectrum::from_rgb(&self.color)
    }
}

impl Debug for Constant {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "ConstantTexture [ color = {:?} ]",
            self.color.as_slice()
        )
    }
}
