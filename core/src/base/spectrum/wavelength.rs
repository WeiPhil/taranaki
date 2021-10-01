use std::ops::{Index, IndexMut};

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

impl<const N: usize> From<&Wavelengths<N>> for GenericSpectrum<N> {
    fn from(wavelengths: &Wavelengths<N>) -> Self {
        wavelengths.0
    }
}

impl<'a, const N: usize> IntoIterator for &'a Wavelengths<N> {
    type Item = <&'a GenericSpectrum<N> as IntoIterator>::Item;
    type IntoIter = <&'a GenericSpectrum<N> as IntoIterator>::IntoIter;
    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<const N: usize> Index<usize> for Wavelengths<N> {
    type Output = Float;

    #[inline]
    fn index(&self, index: usize) -> &Self::Output {
        &self.0[index]
    }
}

impl<const N: usize> IndexMut<usize> for Wavelengths<N> {
    #[inline]
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.0[index]
    }
}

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
