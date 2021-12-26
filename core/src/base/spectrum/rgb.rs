use crate::base::{
    configparsing::{Configurable, TnkiConfigId},
    vector::Color3f,
};

use serde::{Deserialize, Serialize};

pub enum RgbSpectrumType {
    Reflectance,
    Illuminant,
}

/// Configuration structure to parse both wavelength based spectrums
/// and rgb colors. Calling .into() on this type will automatically create
/// an adequate Spectrum type. In rgb mode spectrums are converted to rgb colors
/// while in spectral mode rgb values are uplifted using the Smits uplifting
#[derive(Deserialize, Serialize, Debug, Clone, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RgbSpectrum {
    Reflectance { rgb: Color3f },
    Illuminant { rgb: Color3f },
}

impl Default for RgbSpectrum {
    fn default() -> Self {
        RgbSpectrum::Reflectance {
            rgb: Color3f::repeat(0.5),
        }
    }
}

impl Configurable for RgbSpectrum {
    fn id(&self) -> TnkiConfigId {
        TnkiConfigId::invalid()
    }
}
