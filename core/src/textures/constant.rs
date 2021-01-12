use super::TexturePlugin;
use crate::gen_struct_config;
use crate::utils::vector::*;
use std::fmt::Display;

/// A constant texture
#[derive(Debug, Clone)]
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
    fn eval(&self, _uv: Point2f, _pos: Point3f) -> Color3f {
        self.color
    }
}

/// Printing Diffuse
impl Display for Constant {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "ConstantTexture [ color = {:?} ]",
            self.color.as_slice()
        )
    }
}
