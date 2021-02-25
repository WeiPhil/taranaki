use na::U3;

use super::{FromRGB, FromWavelengths, FromXYZ, GenericSpectrum, ToLuminance, ToRgb, ToXyz};
use crate::base::{color, vector::Color3f, Float};

pub type RGBSpectrum = GenericSpectrum<U3>;

impl FromRGB for RGBSpectrum {
    #[inline]
    fn from_rgb(rgb: &Color3f) -> Self {
        RGBSpectrum::from_slice(rgb.as_slice())
    }
}

impl FromXYZ for RGBSpectrum {
    #[inline]
    fn from_xyz(xyz: &Color3f) -> Self {
        RGBSpectrum::from_slice(color::xyz_to_rgb(xyz).as_slice())
    }
}

impl FromWavelengths for RGBSpectrum {
    fn from_wavelengths(wavelength_values: Vec<(Float, Float)>) -> Self {
        todo!()
    }
}

impl ToXyz for RGBSpectrum {
    #[inline]
    fn to_xyz(self) -> Color3f {
        color::rgb_to_xyz(&self.0)
    }
}

impl ToRgb for RGBSpectrum {
    #[inline]
    fn to_rgb(self) -> Color3f {
        self.0
    }
}

impl ToLuminance for RGBSpectrum {
    #[inline]
    fn to_luminance(self) -> Float {
        color::rgb_to_lum(&self.0)
    }
}

#[test]
fn construction() {
    let a = RGBSpectrum::from_rgb(&Color3f::new(0.1, 0.2, 0.3));
    let b = RGBSpectrum::from_rgb(&Color3f::new(0.4, 0.2, 0.3));
    let c = a + b;
    println!("c : {:?}", c)
}
