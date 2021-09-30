use super::TextureInterface;
use crate::base::{
    bitmap::BitmapStorage,
    records::ItsRecord,
    spectrum::{rgb::RgbSpectrum, Spectrum},
    vector::*,
};
use crate::gen_struct_config;
use std::fmt::Debug;

#[cfg(feature = "spectral")]
use crate::base::spectrum::SampledWavelengths;
/// A constant spectrum texture
#[derive(Clone)]
pub struct Constant {
    constant_bitmap: BitmapStorage,
}

gen_struct_config!(ConstantConfig for Constant, {
    value : RgbSpectrum where "default_value" = RgbSpectrum::Reflectance { rgb: Color3f::repeat(0.5) },
});

impl Constant {
    /// Create a new constant texture with the given color
    pub fn new(config: ConstantConfig) -> Constant {
        let constant_bitmap = match config.value {
            RgbSpectrum::Reflectance { rgb } => {
                BitmapStorage::from_reflectance_rgb(vec![rgb], Vector2s::new(1, 1))
            }
            RgbSpectrum::Illuminant { rgb } => {
                BitmapStorage::from_illuminant_rgb(vec![rgb], Vector2s::new(1, 1))
            }
        };
        Constant { constant_bitmap }
    }

    pub fn from_rgb_spectrum(rgb_spectrum: RgbSpectrum) -> Constant {
        let constant_bitmap = match rgb_spectrum {
            RgbSpectrum::Reflectance { rgb } => {
                BitmapStorage::from_reflectance_rgb(vec![rgb], Vector2s::new(1, 1))
            }
            RgbSpectrum::Illuminant { rgb } => {
                BitmapStorage::from_illuminant_rgb(vec![rgb], Vector2s::new(1, 1))
            }
        };
        Constant { constant_bitmap }
    }
}

impl TextureInterface for Constant {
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

    #[cfg(feature = "rgb")]
    fn eval_at(&self, _uv: &Point2f) -> Spectrum {
        self.constant_bitmap.spectrum_at(0, 0)
    }

    #[cfg(feature = "spectral")]
    fn eval_at(&self, _uv: &Point2f, wavelengths: &SampledWavelengths) -> Spectrum {
        self.constant_bitmap.spectrum_at(0, 0, &wavelengths)
    }

    fn eval_float3(&self, _uv: &Point2f) -> Vector3f {
        self.constant_bitmap.float3_at(0, 0)
    }

    fn mean_float3(&self) -> Vector3f {
        self.constant_bitmap.float3_at(0, 0)
    }
}

impl Debug for Constant {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ConstantTexture")
            .field("value", &self.constant_bitmap.data())
            .finish()
    }
}
