use crate::base::vector::Color3f;

use serde::{Deserialize, Serialize};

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
pub enum RgbSpectrum {
    #[serde(rename = "reflectance")]
    Reflectance { rgb: Color3f },
    #[serde(rename = "illuminant")]
    Illuminant { rgb: Color3f },
}
