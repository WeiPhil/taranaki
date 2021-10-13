use std::ops::{Index, IndexMut};

use crate::base::{ray::Ray, spectrum::INV_SPECTRUM_SAMPLES, Float};

use super::{GenericSpectrum, SpectralPdf, Spectrum, SPECTRUM_SAMPLES};

pub const MIN_WAVELENGTH: Float = 360.0;
pub const MAX_WAVELENGTH: Float = 830.0;
pub const WAVELENGTH_RANGE: Float = MAX_WAVELENGTH - MIN_WAVELENGTH;
pub const SAMPLE_RGB_WAVELENGTHS: bool = MIN_WAVELENGTH == 360.0 && MAX_WAVELENGTH == 830.0;

#[derive(Clone, Debug)]
pub struct Wavelengths<const N: usize>(pub GenericSpectrum<N>);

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

/// Compute the mis weight due to wavelenght dependencies as described in
/// "An Improved Technique for Full Spectral Rendering, Radziszewski et. al 2005" , this
/// simply reduces to 1 for rgb renderers.
#[cfg(feature = "spectral")]
pub fn spectral_weight(spectral_pdf: &SpectralPdf, _ray: &Ray) -> Float {
    spectral_pdf[0] / spectral_pdf.sum()
}

#[cfg(feature = "rgb")]
#[inline(always)]
pub fn spectral_weight(_spectral_pdf: &SpectralPdf, _ray: &Ray) -> Float {
    // For rgb renderers this trivially simplifies to 1 as path are
    // independent of the chosen wavelength
    1.0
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
