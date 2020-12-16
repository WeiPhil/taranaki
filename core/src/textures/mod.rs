pub mod bitmap;
pub mod checkerboard;
pub mod constant;

use crate::gen_enum_config;
use crate::utils::vector::*;
pub use bitmap::Bitmap as BitmapTexture;
pub use bitmap::BitmapConfig as BitmapTextureConfig;
pub use checkerboard::Checkerboard as CheckerboardTexture;
pub use checkerboard::CheckerboardConfig as CheckerboardTextureConfig;
pub use constant::Constant as ConstantTexture;
pub use constant::ConstantConfig as ConstantTextureConfig;
use std::fmt::Display;

#[derive(Debug, Clone)]
pub enum Texture {
    Constant(ConstantTexture),
    Checkerboard(CheckerboardTexture),
    Bitmap(BitmapTexture),
}

gen_enum_config!(TextureConfig for Texture, {
    Constant as "constant" : ConstantTextureConfig,
    Checkerboard as "checkerboard" : CheckerboardTextureConfig,
    Bitmap as "bitmap" : BitmapTextureConfig,
});

impl From<Color3f> for TextureConfig {
    /// Creates a constant texture config when only a color is specified
    fn from(color: Color3f) -> Self {
        TextureConfig::Constant(ConstantTextureConfig { color })
    }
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
