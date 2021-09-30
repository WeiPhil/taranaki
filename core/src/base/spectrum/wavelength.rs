use std::ops::{Deref, DerefMut};

use crate::base::Float;

use super::{GenericSpectrum, SPECTRUM_SAMPLES};

pub const MIN_WAVELENGTH: Float = 380.0;
pub const MAX_WAVELENGTH: Float = 720.0;

#[derive(Clone, Debug)]
pub struct Wavelengths<const N: usize>(GenericSpectrum<N>);

pub type SampledWavelengths = Wavelengths<SPECTRUM_SAMPLES>;

impl<const N: usize> From<Wavelengths<N>> for GenericSpectrum<N> {
    fn from(wavelengths: Wavelengths<N>) -> Self {
        wavelengths.0
    }
}

// impl Deref for Wavelengths {
//     type Target = GenericSpectrum<SPECTRUM_SAMPLES>;

//     fn deref(&self) -> &Self::Target {
//         &self.0
//     }
// }

// impl DerefMut for Wavelengths {
//     fn deref_mut(&mut self) -> &mut Self::Target {
//         &mut self.0
//     }
// }

impl<const N: usize> Wavelengths<N> {
    /// Samples a wavelength between MIN_WAVELENGTH and MAX_WAVELENGTH uniformly given a random sample in [0,1)
    pub fn sample_wavelengths(sample: Float) -> Wavelengths<N> {
        let wavelength = (MAX_WAVELENGTH - MIN_WAVELENGTH) * sample + MIN_WAVELENGTH;
        Wavelengths(GenericSpectrum::from(wavelength))
    }
    pub fn pdf_wavelengths(&self) -> Float {
        todo!()
    }
}
