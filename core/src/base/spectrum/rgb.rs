use na::U3;

use super::{GenericSpectrum, SpectrumConversions};
use crate::base::{color, vector::Color3f, Float};

pub type RgbSpectrum = GenericSpectrum<U3>;

impl SpectrumConversions for RgbSpectrum {
    fn to_xyz(self) -> Color3f {
        color::rgb_to_xyz(&self.0)
    }

    fn to_rgb(self) -> Color3f {
        self.0
    }

    fn from_rgb(rgb: &Color3f) -> Self {
        RgbSpectrum::from_slice(&rgb.data)
    }

    fn from_xyz(xyz: &Color3f) -> Self {
        RgbSpectrum::from_slice(color::xyz_to_rgb(xyz).as_slice())
    }

    fn to_luminance(self) -> Float {
        color::rgb_to_lum(&self.0)
    }
}

#[test]
fn construction() {
    let a = RgbSpectrum::from_rgb(&Color3f::new(0.1, 0.2, 0.3));
    let b = RgbSpectrum::from_rgb(&Color3f::new(0.4, 0.2, 0.3));
    let c = a + b;
    println!("c : {:?}", c)
}
