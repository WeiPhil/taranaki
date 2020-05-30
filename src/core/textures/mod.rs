pub mod bitmap;
pub mod checkerboard;
pub mod constant;

use crate::utils::vector::*;
pub use bitmap::Bitmap;
pub use checkerboard::Checkerboard;
pub use constant::Constant;
use std::fmt::Display;

pub enum Texture {
    Constant(Constant),
    Checkerboard(Checkerboard),
    Bitmap(Bitmap),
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
