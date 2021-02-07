use super::TexturePlugin;
use crate::base::vector::*;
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
            color: config.color.into(),
        }
    }
}

impl TexturePlugin for Constant {
    fn eval(&self, _uv: &Point2f) -> Color3f {
        self.color
    }

    fn mean(&self) -> Color3f {
        self.color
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
