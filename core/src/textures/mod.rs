pub mod bitmap;
pub mod checkerboard;
pub mod constant;

use crate::utils::vector::*;
pub use bitmap::Bitmap as BitmapTexture;
pub use checkerboard::Checkerboard as CheckerboardTexture;
pub use constant::Constant as ConstantTexture;
use std::fmt::Display;

#[derive(Debug, Clone)]
pub enum Texture {
    Constant(ConstantTexture),
    Checkerboard(CheckerboardTexture),
    Bitmap(BitmapTexture),
}

pub trait TexturePlugin {
    // Returns the scattered ray on this material if any with the attenuation
    fn eval(&self, uv: Point2f, pos: Point3f) -> Color3f;
}

impl Display for Texture {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "{}",
            match self {
                Texture::Constant(texture) => texture.to_string(),
                Texture::Checkerboard(texture) => texture.to_string(),
                Texture::Bitmap(texture) => texture.to_string(),
            }
        )
    }
}

impl TexturePlugin for Texture {
    #[inline(always)]
    fn eval(&self, uv: Point2f, pos: Point3f) -> Color3f {
        match self {
            Texture::Constant(texture) => texture.eval(uv, pos),
            Texture::Checkerboard(texture) => texture.eval(uv, pos),
            Texture::Bitmap(texture) => texture.eval(uv, pos),
        }
    }
}
