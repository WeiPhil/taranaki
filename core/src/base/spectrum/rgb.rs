use crate::base::vector::Color3f;

use serde::{Deserialize, Serialize};

pub struct RgbSpectrum {
    rgb: Color3f,
    spectrum_type: RgbSpectrumType,
}

pub enum RgbSpectrumType {
    Reflectance,
    Illuminant,
}

/// Configuration structure to parse both wavelength based spectrums
/// and rgb colors. Calling .into() on this type will automatically create
/// an adequate Spectrum type. In rgb mode spectrums are converted to rgb colors
/// while in spectral mode rgb values are uplifted using the Smits uplifting
#[derive(Deserialize, Serialize, Debug, Clone)]
#[serde(tag = "type")]
pub enum RgbSpectrumConfig {
    #[serde(rename = "reflectance")]
    Reflectance { rgb: Color3f },
    #[serde(rename = "illuminant")]
    Illuminant { rgb: Color3f },
    // #[serde(rename = "wavelengths")]
    // Wavelengths { values: Vec<(Float, Float)> },
}

impl From<RgbSpectrumConfig> for RgbSpectrum {
    fn from(config: RgbSpectrumConfig) -> RgbSpectrum {
        RgbSpectrum::new(config)
    }
}

impl RgbSpectrum {
    pub fn new(config: RgbSpectrumConfig) -> RgbSpectrum {
        match config {
            RgbSpectrumConfig::Reflectance { rgb } => RgbSpectrum {
                rgb,
                spectrum_type: RgbSpectrumType::Reflectance,
            },
            RgbSpectrumConfig::Illuminant { rgb } => RgbSpectrum {
                rgb,
                spectrum_type: RgbSpectrumType::Illuminant,
            },
        }
    }
}
