use super::{ConstantTexture, ConstantTextureConfig, TexturePlugin};
use crate::base::{
    configparsing::variants::reflectance_rgb_or_rgb_spectrum_config,
    records::ItsRecord,
    spectrum::{rgb::RgbSpectrumConfig, Spectrum},
    transform::{Transform2, Transform2Config},
    vector::*,
};
use crate::gen_struct_config;
use std::fmt::Debug;

#[cfg(feature = "spectral")]
use crate::base::spectrum::Wavelengths;

/// A checkerboard texture given two colors, the uv_scale defines the frequency of the pattern
/// TODO: Store spectrum representation!
#[derive(Clone, Debug)]
pub struct Checkerboard {
    color0: ConstantTexture,
    color1: ConstantTexture,
    transform: Transform2,
}

// TODO : reflectance_rgb_or_rgb_spectrum_config

gen_struct_config!(CheckerboardConfig for Checkerboard, {
    #[serde(deserialize_with="reflectance_rgb_or_rgb_spectrum_config")]
    color0 : RgbSpectrumConfig where "default_color0" = RgbSpectrumConfig::Reflectance { rgb: Color3f::repeat(0.5) },
    #[serde(deserialize_with="reflectance_rgb_or_rgb_spectrum_config")]
    color1 : RgbSpectrumConfig where "default_color1" = RgbSpectrumConfig::Reflectance { rgb: Color3f::repeat(0.5) },
    transform: Transform2Config where "default_transform" = Transform2Config::default()
});

impl Checkerboard {
    /// Create a new diffuse BSDF with the given albedo
    pub fn new(config: CheckerboardConfig) -> Checkerboard {
        Checkerboard {
            color0: ConstantTextureConfig {
                value: config.color0,
            }
            .into(),
            color1: ConstantTextureConfig {
                value: config.color1,
            }
            .into(),
            transform: config.transform.into(),
        }
    }
}

impl TexturePlugin for Checkerboard {
    #[inline]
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
    fn eval_at(&self, uv: &Point2f) -> Spectrum {
        let uv = self.transform * uv;
        if (uv.x - uv.x.floor() > 0.5) == (uv.y - uv.y.floor() > 0.5) {
            self.color0.eval_at(&uv)
        } else {
            self.color1.eval_at(&uv)
        }
    }

    #[cfg(feature = "spectral")]
    fn eval_at(&self, uv: &Point2f, wavelengths: &Wavelengths) -> Spectrum {
        let uv = self.transform * uv;
        if (uv.x - uv.x.floor() > 0.5) == (uv.y - uv.y.floor() > 0.5) {
            self.color0.eval_at(&uv, &wavelengths)
        } else {
            self.color1.eval_at(&uv, &wavelengths)
        }
    }

    fn eval_float3(&self, uv: &Point2f) -> Vector3f {
        let uv = self.transform * uv;
        if (uv.x - uv.x.floor() > 0.5) == (uv.y - uv.y.floor() > 0.5) {
            self.color0.eval_float3(&uv)
        } else {
            self.color1.eval_float3(&uv)
        }
    }

    fn mean(&self) -> Spectrum {
        0.5 * self.color0.mean() + self.color1.mean()
    }
}
