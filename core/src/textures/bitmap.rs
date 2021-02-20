use super::TexturePlugin;
use crate::base::{
    bitmap::{from_image_source_type, Bitmap as BitmapStorage, ImageSourceType},
    spectrum::{FromRGB, Spectrum},
    transform::{Transform2, Transform2Config},
    vector::*,
    Float,
};
use crate::gen_struct_config;
use std::{fmt::Debug, path::PathBuf};

/// A bitmap texture
#[derive(Clone)]
pub struct Bitmap {
    /// The underlying data representing the bitmap texture
    bitmap: BitmapStorage,
    /// An optional transform to apply to the uv coordinates
    transform: Transform2,
    /// The mean value of the texture
    mean: Spectrum,
    /// A rescaling factor applied to the output of the texture
    rescale: Float,
}

gen_struct_config!(BitmapConfig for Bitmap, {
    filename: PathBuf where "default_filename" = PathBuf::new(),
    transform: Transform2Config where "default_transform" = Transform2Config::default(),
    rescale: Float where "default_rescale" = 1.0,
    #[serde(deserialize_with="from_image_source_type")]
    source : ImageSourceType where "default_source" = ImageSourceType::Auto,
});

impl Bitmap {
    /// Create a new constant texture with the given color
    pub fn new(config: BitmapConfig) -> Bitmap {
        let bitmap = BitmapStorage::from_file(&config.filename, config.source);
        let mean = Spectrum::from_rgb(&bitmap.compute_mean());

        Bitmap {
            bitmap,
            transform: config.transform.into(),
            mean,
            rescale: config.rescale,
        }
    }

    pub fn storage(&self) -> &BitmapStorage {
        &self.bitmap
    }
}

impl TexturePlugin for Bitmap {
    fn eval(&self, uv: &Point2f) -> Spectrum {
        let mut uv = self.transform * uv;
        // Repeat textures
        uv = Point2f::from(uv.coords - uv.map(Float::floor).coords);
        let width = self.bitmap.width();
        let height = self.bitmap.height();
        // Image-space and uv-space are not the same
        // We can simply use v'= 1-v to get the correct pixel
        let mut pos = Vector2s::new(
            (uv.x * width as Float) as usize,
            ((1.0 - uv.y) * height as Float) as usize,
        );
        // Clamping to storage space
        if pos.x > width - 1 {
            pos.x = width - 1
        }
        if pos.y > height - 1 {
            pos.y = height - 1
        }
        Spectrum::from_rgb(self.bitmap.at(pos.x, pos.y)) * self.rescale
    }

    fn eval_vector3f(&self, uv: &Point2f) -> Vector3f {
        let mut uv = self.transform * uv;
        // Repeat textures
        uv = Point2f::from(uv.coords - uv.map(Float::floor).coords);
        let width = self.bitmap.width();
        let height = self.bitmap.height();
        // Image-space and uv-space are not the same
        // We can simply use v'= 1-v to get the correct pixel
        let mut pos = Vector2s::new(
            (uv.x * width as Float) as usize,
            ((1.0 - uv.y) * height as Float) as usize,
        );
        // Clamping to storage space
        if pos.x > width - 1 {
            pos.x = width - 1
        }
        if pos.y > height - 1 {
            pos.y = height - 1
        }
        self.bitmap.at(pos.x, pos.y) * self.rescale
    }

    fn mean(&self) -> Spectrum {
        self.mean * self.rescale
    }
}

impl Debug for Bitmap {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "BitmapTexture [ color = {:?} ]", self.bitmap)
    }
}
