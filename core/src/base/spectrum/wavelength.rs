use crate::base::{color, vector::Color3f, Float};

use super::{cie::*, FromRGB, FromXYZ, GenericSpectrum, SpectrumType, ToLuminance, ToRgb, ToXyz};

use na::U1;

pub const MIN_WAVELENGTH: Float = 380.0;
pub const MAX_WAVELENGTH: Float = 700.0;
pub const WAVELENGTH_SAMPLES: usize = 1;

pub type WavelengthSamples = U1;
pub type Wavelengths = GenericSpectrum<WavelengthSamples>;
pub type WavelengthSpectrum = GenericSpectrum<WavelengthSamples>;

/// Integrate a spectrum (values,wavelenghts) between start_wavelenght and end_wavelength
/// assuming the samples to describe a piecewise linear function
pub fn integrate_spectrum(
    spectrum_values: &[f64],
    wavelengths: &[f64],
    start_wavelength: f64,
    end_wavelength: f64,
) -> f64 {
    let num_samples = wavelengths.len();
    assert_eq!(num_samples, spectrum_values.len());
    if num_samples == 1 {
        return spectrum_values[0];
    }

    // Handle ill-cases
    if end_wavelength <= wavelengths[0] {
        return spectrum_values[0];
    } else if start_wavelength >= wavelengths[num_samples - 1] {
        return spectrum_values[num_samples - 1];
    }

    // Check we have a strictly increasing sequence of wavelengths
    for i in 0..(num_samples - 1) {
        assert!(wavelengths[i + 1] > wavelengths[i]);
    }

    let mut integral = 0.0;

    // Add contributions outside of the passed wavelength range (using the first/last value outside of the range)
    if wavelengths[0] > start_wavelength {
        integral += spectrum_values[0] * (wavelengths[0] - start_wavelength)
    } else if wavelengths[num_samples - 1] < end_wavelength {
        integral +=
            spectrum_values[num_samples - 1] * (end_wavelength - wavelengths[num_samples - 1])
    }

    // get the first sample index
    let mut index = 0;
    while start_wavelength > wavelengths[index + 1] {
        index += 1;
    }
    assert!(index + 1 < num_samples);

    // Add all the contributions
    let interpolate = |wavelenght, i| -> f64 {
        let weight = (wavelenght - wavelengths[i]) / (wavelengths[i + 1] - wavelengths[i]);
        (1.0 - weight) * spectrum_values[i] + weight * spectrum_values[i + 1]
    };

    while index + 1 < num_samples && end_wavelength >= wavelengths[index] {
        let w_start = start_wavelength.max(wavelengths[index]);
        let w_end = end_wavelength.min(wavelengths[index + 1]);

        integral +=
            0.5 * (interpolate(w_start, index) + interpolate(w_end, index)) * (w_end - w_start);

        index += 1;
    }
    integral / (end_wavelength - start_wavelength)
}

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
        // Single wavelength only
        Color3f::new(
            self[0] * cie_lerp(&CIE_X, spectrum[0] as f64) as Float,
            self[0] * cie_lerp(&CIE_Y, spectrum[0] as f64) as Float,
            self[0] * cie_lerp(&CIE_Z, spectrum[0] as f64) as Float,
        )
    }
}

impl FromWavelengths for WavelengthSpectrum {
    fn from_wavelengths(wavelength_values: Vec<(Float, Float)>) -> Self {
        todo!()
    }
}

impl ToRgb for WavelengthSpectrum {
    fn to_rgb(self, _wavelengths: &WavelengthSpectrum) -> Color3f {
        todo!()
    }
}

impl FromRGB for WavelengthSpectrum {
    #[inline]
    fn from_rgb(rgb: &Color3f, spectrum_type: SpectrumType) -> Self {
        // SampledSpectrum r;
        // if (type == SpectrumType::Reflectance) {
        //     // Convert reflectance spectrum to RGB
        //     if (rgb[0] <= rgb[1] && rgb[0] <= rgb[2]) {
        //         // Compute reflectance _SampledSpectrum_ with _rgb[0]_ as minimum
        //         r += rgb[0] * rgbRefl2SpectWhite;
        //         if (rgb[1] <= rgb[2]) {
        //             r += (rgb[1] - rgb[0]) * rgbRefl2SpectCyan;
        //             r += (rgb[2] - rgb[1]) * rgbRefl2SpectBlue;
        //         } else {
        //             r += (rgb[2] - rgb[0]) * rgbRefl2SpectCyan;
        //             r += (rgb[1] - rgb[2]) * rgbRefl2SpectGreen;
        //         }
        //     } else if (rgb[1] <= rgb[0] && rgb[1] <= rgb[2]) {
        //         // Compute reflectance _SampledSpectrum_ with _rgb[1]_ as minimum
        //         r += rgb[1] * rgbRefl2SpectWhite;
        //         if (rgb[0] <= rgb[2]) {
        //             r += (rgb[0] - rgb[1]) * rgbRefl2SpectMagenta;
        //             r += (rgb[2] - rgb[0]) * rgbRefl2SpectBlue;
        //         } else {
        //             r += (rgb[2] - rgb[1]) * rgbRefl2SpectMagenta;
        //             r += (rgb[0] - rgb[2]) * rgbRefl2SpectRed;
        //         }
        //     } else {
        //         // Compute reflectance _SampledSpectrum_ with _rgb[2]_ as minimum
        //         r += rgb[2] * rgbRefl2SpectWhite;
        //         if (rgb[0] <= rgb[1]) {
        //             r += (rgb[0] - rgb[2]) * rgbRefl2SpectYellow;
        //             r += (rgb[1] - rgb[0]) * rgbRefl2SpectGreen;
        //         } else {
        //             r += (rgb[1] - rgb[2]) * rgbRefl2SpectYellow;
        //             r += (rgb[0] - rgb[1]) * rgbRefl2SpectRed;
        //         }
        //     }
        //     r *= .94;
        // } else {
        //     // Convert illuminant spectrum to RGB
        //     if (rgb[0] <= rgb[1] && rgb[0] <= rgb[2]) {
        //         // Compute illuminant _SampledSpectrum_ with _rgb[0]_ as minimum
        //         r += rgb[0] * rgbIllum2SpectWhite;
        //         if (rgb[1] <= rgb[2]) {
        //             r += (rgb[1] - rgb[0]) * rgbIllum2SpectCyan;
        //             r += (rgb[2] - rgb[1]) * rgbIllum2SpectBlue;
        //         } else {
        //             r += (rgb[2] - rgb[0]) * rgbIllum2SpectCyan;
        //             r += (rgb[1] - rgb[2]) * rgbIllum2SpectGreen;
        //         }
        //     } else if (rgb[1] <= rgb[0] && rgb[1] <= rgb[2]) {
        //         // Compute illuminant _SampledSpectrum_ with _rgb[1]_ as minimum
        //         r += rgb[1] * rgbIllum2SpectWhite;
        //         if (rgb[0] <= rgb[2]) {
        //             r += (rgb[0] - rgb[1]) * rgbIllum2SpectMagenta;
        //             r += (rgb[2] - rgb[0]) * rgbIllum2SpectBlue;
        //         } else {
        //             r += (rgb[2] - rgb[1]) * rgbIllum2SpectMagenta;
        //             r += (rgb[0] - rgb[2]) * rgbIllum2SpectRed;
        //         }
        //     } else {
        //         // Compute illuminant _SampledSpectrum_ with _rgb[2]_ as minimum
        //         r += rgb[2] * rgbIllum2SpectWhite;
        //         if (rgb[0] <= rgb[1]) {
        //             r += (rgb[0] - rgb[2]) * rgbIllum2SpectYellow;
        //             r += (rgb[1] - rgb[0]) * rgbIllum2SpectGreen;
        //         } else {
        //             r += (rgb[1] - rgb[2]) * rgbIllum2SpectYellow;
        //             r += (rgb[0] - rgb[1]) * rgbIllum2SpectRed;
        //         }
        //     }
        //     r *= .86445f;
        // }
        // return r.Clamp();

        todo!()
    }
}

impl FromXYZ for WavelengthSpectrum {
    #[inline]
    fn from_xyz(xyz: &Color3f, spectrum_type: SpectrumType) -> Self {
        WavelengthSpectrum::from_rgb(&color::xyz_to_rgb(&xyz), spectrum_type)
    }
}

impl ToLuminance for WavelengthSpectrum {
    #[inline]
    fn to_luminance(self, _wavelengths: &WavelengthSpectrum) -> Float {
        // Get Y by integrating cor
        todo!()
    }
}
