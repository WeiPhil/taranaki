use super::TexturePlugin;
use crate::gen_struct_config;
use crate::utils;
use crate::utils::vector::*;
use std::{fmt::Display, path::PathBuf};
use utils::{Float, UInt};

/// A bitmap texture
#[derive(Debug, Clone)]
pub struct Bitmap {
    bitmap: utils::bitmap::Bitmap,
}

gen_struct_config!(BitmapConfig for Bitmap, { filename: PathBuf where "default_filename" = PathBuf::new() });

impl Bitmap {
    /// Create a new constant texture with the given color
    pub fn new(config: BitmapConfig) -> Bitmap {
        Bitmap {
            bitmap: utils::bitmap::Bitmap::from_file(&config.filename),
        }
    }
}

impl TexturePlugin for Bitmap {
    fn eval(&self, uv: Point2f, _pos: Point3f) -> Color3f {
        let width = self.bitmap.width();
        let height = self.bitmap.height();
        let mut pos = Point2u::new(
            (uv.x * width as Float) as UInt,
            (uv.y * height as Float) as UInt,
        );
        if pos.x > width - 1 {
            pos.x = width - 1
        }
        if pos.y > height - 1 {
            pos.y = height - 1
        }
        self.bitmap.at(pos)
    }
}

/// Printing Diffuse
impl Display for Bitmap {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "BitmapTexture [ color = {} ]", self.bitmap)
    }
}
