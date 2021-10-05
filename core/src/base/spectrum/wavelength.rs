use std::ops::{Index, IndexMut};

use statrs::distribution::Continuous;

use crate::base::Float;

use super::{GenericSpectrum, SPECTRUM_SAMPLES};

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

/// Wavelength rotation function (Eq.5 in Hero Wavlength Spectral Sampling, Wilkie et al. 2014)
pub fn wavelength_rotation(hero_wavelength: Float, channel: usize) -> Float {
    debug_assert!(channel < SPECTRUM_SAMPLES);

    ((hero_wavelength - MIN_WAVELENGTH
        + (channel as Float / SPECTRUM_SAMPLES as Float) * WAVELENGTH_RANGE)
        % WAVELENGTH_RANGE)
        + MIN_WAVELENGTH
}

impl<const N: usize> Wavelengths<N> {
    /// Samples a herowavelength between MIN_WAVELENGTH and MAX_WAVELENGTH uniformly given a random sample in [0,1)
    /// and deterministically generate additional wavelengths by rotation
    pub fn sample_wavelengths(sample: Float) -> Wavelengths<N> {
        use crate::statrs::distribution::ContinuousCDF;

        let beta_dist = statrs::distribution::Beta::new(1.0, 3.0).unwrap();
        let sample = beta_dist.inverse_cdf(sample.into()) as Float;
        let hero_wavelength = WAVELENGTH_RANGE * sample + MIN_WAVELENGTH;

        let mut sampled = GenericSpectrum::from(hero_wavelength);
        for channel in 1..SPECTRUM_SAMPLES {
            sampled[channel] = wavelength_rotation(hero_wavelength, channel)
        }

        Wavelengths(sampled)
    }

    pub fn hero_wavelength_pdf(&self) -> Float {
        let beta_dist = statrs::distribution::Beta::new(1.0, 3.0).unwrap();

        let sample = (self[0] - MIN_WAVELENGTH) / WAVELENGTH_RANGE;

        beta_dist.pdf(sample.into()) as Float
    }

    pub fn pdf_wavelengths(&self) -> Float {
        todo!()
    }
}
