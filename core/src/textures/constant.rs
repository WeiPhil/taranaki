use super::TexturePlugin;
use crate::base::{
    bitmap::BitmapStorage,
    records::ItsRecord,
    spectrum::{Spectrum, SpectrumConfig},
    vector::*,
    Float,
};
use crate::gen_struct_config;
use std::fmt::Debug;

/// A constant spectrum texture
#[derive(Clone)]
pub struct Constant {
    constant_bitmap: BitmapStorage,
}

gen_struct_config!(ConstantConfig for Constant, {
    value : SpectrumConfig where "default_value" = SpectrumConfig::Reflectance { rgb: Color3f::repeat(0.5) },
});

impl Constant {
    /// Create a new constant texture with the given color
    pub fn new(config: ConstantConfig) -> Constant {
        let constant_bitmap = match config.value {
            SpectrumConfig::Reflectance { rgb } => {
                BitmapStorage::from_reflectance_rgb(vec![rgb], Vector2s::new(1, 1))
            }
            SpectrumConfig::Illuminant { rgb } => {
                BitmapStorage::from_illuminant_rgb(vec![rgb], Vector2s::new(1, 1))
            }
            SpectrumConfig::Wavelengths { values } => {
                let (wavelenghts, values): (Vec<Float>, Vec<Float>) = values.into_iter().unzip();
                BitmapStorage::from_spectrum_wavelenghts(wavelenghts, values, Vector2s::new(1, 1))
            }
        };
        Constant { constant_bitmap }
    }
}

impl TexturePlugin for Constant {
    fn eval(&self, its: &ItsRecord) -> Spectrum {
        #[cfg(feature = "rgb")]
        {
            self.eval_at(&its.uv)
        }
        #[cfg(feature = "spectral")]
        {
            self.eval_at(&its.uv, &its.wave_i);
        }
    }

    #[cfg(feature = "rgb")]
    fn eval_at(&self, _uv: &Point2f) -> Spectrum {
        self.constant_bitmap.spectrum_at(0, 0)
    }

    #[cfg(feature = "spectral")]
    fn eval_at(&self, _uv: &Point2f, wavelengths: &Wavelengths) -> Spectrum {
        self.constant_bitmap.spectrum_at(0, 0, &wavelengths)
    }

    fn eval_float3(&self, _uv: &Point2f) -> Vector3f {
        self.constant_bitmap.float3_at(0, 0)
    }

    fn mean(&self) -> Spectrum {
        self.constant_bitmap.spectrum_at(0, 0)
    }
}

impl Debug for Constant {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ConstantTexture")
            .field("value", &self.constant_bitmap.data())
            .finish()
    }
}
