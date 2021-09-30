use super::TextureInterface;
use crate::base::{
    bitmap::{from_data_format, BitmapStorage, DataFormat},
    records::ItsRecord,
    spectrum::{Spectrum, Zero},
    transform::{Transform2, Transform2Config},
    vector::*,
    Float,
};
use crate::gen_struct_config;
use std::{fmt::Debug, path::PathBuf};

#[cfg(feature = "spectral")]
use crate::base::spectrum::SampledWavelengths;

/// A bitmap texture
#[derive(Clone)]
pub struct Bitmap {
    /// The underlying data representing the bitmap texture
    bitmap: BitmapStorage,
    /// An optional transform to apply to the uv coordinates
    transform: Transform2,
    /// The mean value of the texture assuming elements of the texture to be vector of three floats
    mean: Vector3f,
    /// A rescaling factor applied to the output of the texture
    rescale: Float,
}

gen_struct_config!(BitmapConfig for Bitmap, {
    filename: PathBuf where "default_filename" = PathBuf::new(),
    rescale: Float where "default_rescale" = 1.0,
    #[serde(deserialize_with="from_data_format")]
    format : DataFormat where "default_format" = DataFormat::Auto,
    transform: Transform2Config where "default_transform" = Transform2Config::default(),
});

impl Bitmap {
    /// Create a new bitmap texture from the given configuration file
    pub fn new(config: BitmapConfig) -> Bitmap {
        let bitmap = match BitmapStorage::load_from_file(&config.filename, config.format) {
            Ok(bitmap) => bitmap,
            Err(error) => {
                error!("Error while loading bitmap from file : {}, using a constant unit bitmap instead", error);
                let mut bitmap = BitmapStorage::from_float3(
                    vec![Vector3f::zeros()],
                    Vector2s::new(1, 1),
                    DataFormat::Raw3,
                );
                bitmap.convert_into(config.format);
                return Bitmap {
                    bitmap,
                    transform: config.transform.into(),
                    mean: Vector3f::new(1.0, 1.0, 1.0),
                    rescale: config.rescale,
                };
            }
        };
        let mean = bitmap
            .data()
            .chunks_exact(3)
            .fold(Vector3f::zero(), |res, vec| {
                res + Vector3f::from_fn(|i, _| vec[i])
            })
            / (bitmap.data().len() / 3) as Float;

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

    pub fn set_rescale(&mut self, rescale: Float) {
        self.rescale = rescale;
    }
}

impl TextureInterface for Bitmap {
    fn eval(&self, its: &ItsRecord) -> Spectrum {
        #[cfg(feature = "rgb")]
        {
            self.eval_at(&its.uv)
        }
        #[cfg(feature = "spectral")]
        {
            self.eval_at(&its.uv, &its.wavelengths)
        }
    }

    /// Evaluates the underlying texture at a the given texture coordinate
    #[cfg(feature = "rgb")]
    fn eval_at(&self, uv: &Point2f) -> Spectrum {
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
        self.bitmap.spectrum_at(pos.x, pos.y) * self.rescale
    }

    /// Evaluates the underlying texture at a the given texture coordinate and wavelengths
    #[cfg(feature = "spectral")]
    fn eval_at(&self, uv: &Point2f, wavelengths: &SampledWavelengths) -> Spectrum {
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
        self.bitmap.spectrum_at(pos.x, pos.y, &wavelengths) * self.rescale
    }

    fn eval_float3(&self, uv: &Point2f) -> Vector3f {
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
        self.bitmap.float3_at(pos.x, pos.y) * self.rescale
    }

    fn mean_float3(&self) -> Vector3f {
        self.mean * self.rescale
    }
}

impl Debug for Bitmap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BitmapTexture")
            .field("storage", &self.bitmap)
            .field("transform", &self.transform)
            .field("mean", &self.mean)
            .field("rescale", &self.rescale)
            .finish()
    }
}
