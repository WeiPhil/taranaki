use std::ops::{Index, IndexMut};

use crate::base::{ray::Ray, Float};

use super::{GenericSpectrum, SpectralPdf, SPECTRUM_SAMPLES};

pub const MIN_WAVELENGTH: Float = 380.0;
pub const MAX_WAVELENGTH: Float = 720.0;
pub const WAVELENGTH_RANGE: Float = MAX_WAVELENGTH - MIN_WAVELENGTH;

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

/// Wavelength rotation function (Eq.5 in Hero Wavelength Spectral Sampling, Wilkie et al. 2014)
pub fn wavelength_rotation(selected_wavelength: Float, channel: usize) -> Float {
    debug_assert!(channel < SPECTRUM_SAMPLES);

    ((selected_wavelength - MIN_WAVELENGTH
        + (channel as Float / SPECTRUM_SAMPLES as Float) * WAVELENGTH_RANGE)
        % WAVELENGTH_RANGE)
        + MIN_WAVELENGTH
}

/// Compute the mis weight due to wavelenght dependencies as described in
/// "An Improved Technique for Full Spectral Rendering, Radziszewski et. al 2005" , this
/// simply reduces to 1 for rgb renderers.
#[cfg(feature = "spectral")]
pub fn spectral_weight(spectral_pdf: &SpectralPdf, ray: &Ray) -> Float {
    ray.wavelength_pdf * spectral_pdf[0] / (ray.wavelength_pdf * spectral_pdf).sum()
}

#[cfg(feature = "rgb")]
#[inline(always)]
pub fn spectral_weight(_spectral_pdf: &SpectralPdf, _ray: &Ray) -> Float {
    // For rgb renderers this trivially simplifies to 1 as path are
    // independent of the chosen wavelength
    1.0
}

impl<const N: usize> Wavelengths<N> {
    /// Samples a herowavelength between MIN_WAVELENGTH and MAX_WAVELENGTH uniformly with its associated pdf
    /// and deterministically generate additional wavelengths by rotation
    pub fn sample(sample: Float) -> (Wavelengths<N>, Float) {
        let selected_wavelength = WAVELENGTH_RANGE * sample + MIN_WAVELENGTH;

        let mut sampled = GenericSpectrum::from(selected_wavelength);
        for channel in 1..SPECTRUM_SAMPLES {
            sampled[channel] = wavelength_rotation(selected_wavelength, channel)
        }

        (Wavelengths(sampled), 1.0)
    }

    /// Probability distribution of sampling the given wavelength
    pub fn pdf(_wavelengths: &Wavelengths<N>) -> Float {
        todo!()
    }
}
