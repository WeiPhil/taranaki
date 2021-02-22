use crate::base::{color, vector::Color3f, Float, Int};

use super::{cie::*, FromRGB, FromXYZ, GenericSpectrum, ToLuminance, ToRgb, ToXyz};

use na::U1;

pub const MIN_WAVELENGTH: Float = 380.0;
pub const MAX_WAVELENGTH: Float = 700.0;
pub const WAVELENGHT_SAMPLES: Int = 1;

pub type WavelengthSamples = U1;
pub type Wavelengths = GenericSpectrum<WavelengthSamples>;
pub type WavelengthSpectrum = GenericSpectrum<WavelengthSamples>;

impl Wavelengths {
    pub fn sample_wavelengths(sample: Float) -> Wavelengths {
        let wavelength = (MAX_WAVELENGTH - MIN_WAVELENGTH) * sample + MIN_WAVELENGTH;
        Wavelengths::repeat(wavelength)
    }
    pub fn pdf_wavelengths(&self) -> Float {
        todo!()
    }
}

impl ToXyz for WavelengthSpectrum {
    fn to_xyz(self, spectrum: &WavelengthSpectrum) -> Color3f {
        // Single wavelength
        Color3f::new(
            self[0] * cie_lerp(&CIE_X, spectrum[0] as f64) as Float,
            self[0] * cie_lerp(&CIE_Y, spectrum[0] as f64) as Float,
            self[0] * cie_lerp(&CIE_Z, spectrum[0] as f64) as Float,
        )
    }
}

impl ToRgb for WavelengthSpectrum {
    fn to_rgb(self, _wavelengths: &WavelengthSpectrum) -> Color3f {
        todo!()
    }
}

impl ToLuminance for WavelengthSpectrum {
    fn to_luminance(self) -> Float {
        todo!()
    }
}

impl FromRGB for WavelengthSpectrum {
    #[inline]
    fn from_rgb(rgb: &Color3f) -> Self {
        let _xyz = color::rgb_to_xyz(&rgb);
        todo!()
    }
}

impl FromXYZ for WavelengthSpectrum {
    #[inline]
    fn from_xyz(_xyz: &Color3f) -> Self {
        todo!()
    }
}

impl ToLuminance for WavelengthSpectrum {
    #[inline]
    fn to_luminance(self, _wavelengths: &WavelengthSpectrum) -> Float {
        // Get Y by integrating cor
        todo!()
    }
}
