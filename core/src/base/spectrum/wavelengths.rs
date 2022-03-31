use std::ops::{Index, IndexMut};

use na::Scalar;

use crate::base::{spectrum::INV_SPECTRUM_SAMPLES, Float, FloatTrait, ScalarFloat};

use super::{GenericSpectrum, Spectrum, SPECTRUM_SAMPLES};

pub const MIN_WAVELENGTH: ScalarFloat = 360.0;
pub const MAX_WAVELENGTH: ScalarFloat = 830.0;
pub const WAVELENGTH_RANGE: ScalarFloat = MAX_WAVELENGTH - MIN_WAVELENGTH;
pub const SAMPLE_RGB_WAVELENGTHS: bool = MIN_WAVELENGTH == 360.0 && MAX_WAVELENGTH == 830.0;

#[derive(Clone, Debug)]
pub struct Wavelengths<T, const N: usize>(GenericSpectrum<T, N>);

pub type SampledWavelengths = Wavelengths<ScalarFloat, SPECTRUM_SAMPLES>;

impl<T, const N: usize> From<Wavelengths<T, N>> for GenericSpectrum<T, N> {
    fn from(wavelengths: Wavelengths<T, N>) -> Self {
        wavelengths.0
    }
}

impl<T: Clone, const N: usize> From<&Wavelengths<T, N>> for GenericSpectrum<T, N> {
    fn from(wavelengths: &Wavelengths<T, N>) -> Self {
        wavelengths.0.clone()
    }
}

impl<const N: usize> From<ScalarFloat> for Wavelengths<ScalarFloat, N> {
    fn from(value: ScalarFloat) -> Self {
        Wavelengths(GenericSpectrum::from(value))
    }
}

#[cfg(feature = "forward_autodiff")]
impl<const N: usize> From<ScalarFloat> for Wavelengths<ScalarFloat, N> {
    fn from(value: ScalarFloat) -> Self {
        Wavelengths(GenericSpectrum::from(value))
    }
}

impl<'a, T: na::Scalar + FloatTrait, const N: usize> IntoIterator for &'a Wavelengths<T, N> {
    type Item = <&'a GenericSpectrum<T, N> as IntoIterator>::Item;
    type IntoIter = <&'a GenericSpectrum<T, N> as IntoIterator>::IntoIter;
    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<T, const N: usize> Index<usize> for Wavelengths<T, N> {
    type Output = T;

    #[inline]
    fn index(&self, index: usize) -> &Self::Output {
        &self.0[index]
    }
}

impl<T, const N: usize> IndexMut<usize> for Wavelengths<T, N> {
    #[inline]
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.0[index]
    }
}

// Constructors for wavelenghts
impl<T: Scalar + Copy, const N: usize> Wavelengths<T, N> {
    pub fn from_slice<F: Copy + Into<T>>(slice: &[F]) -> Wavelengths<T, N> {
        Wavelengths(GenericSpectrum::from_slice(slice))
    }

    pub fn from_data(data: na::ArrayStorage<T, N, 1>) -> Wavelengths<T, N> {
        Wavelengths(GenericSpectrum::from_data(data))
    }

    pub fn repeat<F: Into<T>>(value: F) -> Wavelengths<T, N> {
        Wavelengths(GenericSpectrum::repeat(value))
    }
}

impl<T, const N: usize> Wavelengths<T, N> {
    /// Samples a wavelength packet with it's associated pdf and weight (1/pdf)
    /// The pdf is chosen to improve rgb data rendering
    /// for more info see "An Improved Technique for Full Spectral Rendering,"
    pub fn sample_spectrum(sample: ScalarFloat) -> (SampledWavelengths, Spectrum, Spectrum) {
        let mut samples = Spectrum::from(sample);
        for i in 1..SPECTRUM_SAMPLES {
            // Rotated samples
            samples[i] =
                ScalarFloat::from((sample + (i as ScalarFloat * INV_SPECTRUM_SAMPLES)) % 1.0);
        }

        if SAMPLE_RGB_WAVELENGTHS {
            // Radziszewski et. al 2005
            let wavelengths = Spectrum::from(538.0)
                - (Spectrum::from(0.8569106254698279) - 1.8275019724092267 * samples).atanh()
                    * 138.88888888888889;

            let tmp = (0.0072 * (wavelengths - Spectrum::from(538.0))).cosh();

            (
                Wavelengths(wavelengths),
                (253.82 * tmp * tmp).recip(),
                253.82 * tmp * tmp,
            )
        } else {
            // Uniform sampling
            (
                Wavelengths(WAVELENGTH_RANGE * samples + Spectrum::from(MIN_WAVELENGTH)),
                Spectrum::from(WAVELENGTH_RANGE).recip(),
                Spectrum::from(WAVELENGTH_RANGE),
            )
        }
    }

    /// Probability distribution of sampling the given wavelength (assuming sample_spectrum was used to generate the wavelength packet)
    pub fn pdf_spectrum(wavelength: ScalarFloat) -> ScalarFloat {
        if SAMPLE_RGB_WAVELENGTHS {
            if (MIN_WAVELENGTH..=MAX_WAVELENGTH).contains(&wavelength) {
                let tmp = (0.0072 * (wavelength - 538.0)).cosh().recip();
                0.003939804229326285 * tmp * tmp
            } else {
                0.0
            }
        } else {
            // Uniform sampling otherwise
            1.0 / WAVELENGTH_RANGE
        }
    }
}
