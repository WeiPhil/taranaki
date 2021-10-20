use std::ops::{Index, IndexMut};

use crate::base::{spectrum::INV_SPECTRUM_SAMPLES, Float};

use super::{GenericSpectrum, Spectrum, SPECTRUM_SAMPLES};

pub const MIN_WAVELENGTH: Float = 360.0;
pub const MAX_WAVELENGTH: Float = 830.0;
pub const WAVELENGTH_RANGE: Float = MAX_WAVELENGTH - MIN_WAVELENGTH;
pub const SAMPLE_RGB_WAVELENGTHS: bool = MIN_WAVELENGTH == 360.0 && MAX_WAVELENGTH == 830.0;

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

impl<const N: usize> From<Float> for Wavelengths<N> {
    fn from(value: Float) -> Self {
        Wavelengths::repeat(value)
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

// Constructors for wavelenghts
impl<const N: usize> Wavelengths<N> {
    pub fn from_slice(slice: &[Float]) -> Wavelengths<N> {
        Wavelengths(GenericSpectrum::from_slice(slice))
    }

    pub fn from_data(data: na::ArrayStorage<Float, N, 1>) -> Wavelengths<N> {
        Wavelengths(GenericSpectrum::from_data(data))
    }

    pub fn repeat(value: Float) -> Wavelengths<N> {
        Wavelengths(GenericSpectrum::repeat(value))
    }
}

impl<const N: usize> Wavelengths<N> {
    /// Samples a wavelength packet with it's associated pdf and weight (1/pdf)
    /// The pdf is chosen to improve rgb data rendering
    /// for more info see "An Improved Technique for Full Spectral Rendering,"
    pub fn sample_spectrum(sample: Float) -> (Wavelengths<SPECTRUM_SAMPLES>, Spectrum, Spectrum) {
        let mut samples = Spectrum::from(sample);
        for i in 1..SPECTRUM_SAMPLES {
            // Rotated samples
            samples[i] = (sample + (i as Float * INV_SPECTRUM_SAMPLES)) % 1.0;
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
    pub fn pdf_spectrum(wavelengths: &Wavelengths<N>) -> Float {
        if SAMPLE_RGB_WAVELENGTHS {
            if wavelengths[0] >= MIN_WAVELENGTH && wavelengths[0] <= MAX_WAVELENGTH {
                let tmp = (0.0072 * (wavelengths[0] - 538.0)).cosh().recip();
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
