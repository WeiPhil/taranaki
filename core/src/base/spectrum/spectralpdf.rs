use crate::base::ScalarFloat;

use std::ops::{Mul, MulAssign};

#[cfg(feature = "spectral")]
use na::SVector;

#[cfg(feature = "spectral")]
use crate::base::spectrum::{Spectrum, SPECTRUM_SAMPLES};

#[cfg(feature = "spectral")]
/// Spectral rendering introduces wavelength dependencies that some BSDFs might
/// leverage for improved sampling. A SpectralPdf represents the pdf of each channel separately.
pub type SpectralPdf = Spectrum;

#[cfg(feature = "rgb")]
/// For rgb rendering the spectral pdf is always the same for every channel
/// and can therefore be represented solely as a ScalarFloat  
pub type SpectralPdf = ScalarFloat;

/// When tracking spectral pdf accumulations along a path
/// product of very small pdfs often lead to incorrect floating point
/// rounding errors which lead to division by zero if not handled correctly.
/// This structure allows common operation with SpectralPdf while avoiding the
/// mentionned issues by pre-dividing the spectral pdf by it's first channel.
/// While this can seem problematic at first, we notice that we only need to compute
/// MIS weights of the wavelength's dependent pdfs relative to the channel that constructs
/// the path.
#[cfg(feature = "spectral")]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpectralPdfAccumulator(SVector<ScalarFloat, SPECTRUM_SAMPLES>);

/// When tracking spectral pdf accumulations along a path
/// product of very small pdfs often lead to incorrect floating point
/// rounding errors which lead to division by zero if not handled correctly.
/// This structure allows common operation with SpectralPdf while avoiding the
/// mentionned issues by pre-dividing the spectral pdf by it's first channel.
/// While this can seem problematic at first, we notice that we only need to compute
/// MIS weights of the wavelength's dependent pdfs relative to the channel that constructs
/// the path.
#[cfg(feature = "rgb")]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpectralPdfAccumulator(ScalarFloat);

impl SpectralPdfAccumulator {
    pub fn new() -> Self {
        #[cfg(feature = "spectral")]
        {
            SpectralPdfAccumulator(SVector::<ScalarFloat, SPECTRUM_SAMPLES>::repeat(1.0))
        }
        #[cfg(feature = "rgb")]
        {
            SpectralPdfAccumulator(ScalarFloat::from(1.0))
        }
    }

    /// Compute the mis weight due to wavelenght dependencies as described in
    /// "An Improved Technique for Full Spectral Rendering, Radziszewski et. al 2005".
    /// For rgb renderers this trivially simplifies to 1 as path are
    /// independent of the chosen wavelength.
    #[cfg(feature = "spectral")]
    pub fn mis_weight(&self) -> ScalarFloat {
        ScalarFloat::from(1.0) / self.0.sum()
    }

    /// Compute the mis weight due to wavelenght dependencies as described in
    /// "An Improved Technique for Full Spectral Rendering, Radziszewski et. al 2005".
    /// For rgb renderers this trivially simplifies to 1 as path are
    /// independent of the chosen wavelength.
    #[cfg(feature = "rgb")]
    #[inline(always)]
    pub fn mis_weight(&self) -> ScalarFloat {
        // For rgb renderers this trivially simplifies to 1 as path are
        // independent of the chosen wavelength
        ScalarFloat::from(1.0)
    }
}

/******* Spectral Weight operations *******/

macro_rules! impl_spectral_pdf_aggregate_variant {
    ($operatortrait:ident,$operatorfunc:ident,$othertype:ty; $self:ident,$other:ident => $resultref:block , $result:block) => {
        impl $operatortrait<&$othertype> for SpectralPdfAccumulator
        {
            type Output = SpectralPdfAccumulator;

            #[inline(always)]
            fn $operatorfunc($self, $other: &$othertype) -> Self {
                $resultref
            }
        }

        impl $operatortrait<$othertype> for SpectralPdfAccumulator
        {
            type Output = SpectralPdfAccumulator;

            #[inline(always)]
            fn $operatorfunc($self, $other: $othertype) -> Self {
                $result
            }
        }

        #[cfg(feature = "spectral")]
        impl $operatortrait<$othertype> for &SpectralPdfAccumulator
        {
            type Output = SpectralPdfAccumulator;

            #[inline(always)]
            fn $operatorfunc($self, $other: $othertype) -> SpectralPdfAccumulator {
                $result
            }
        }

        #[cfg(feature = "spectral")]
        impl $operatortrait<&$othertype> for &SpectralPdfAccumulator
        {
            type Output = SpectralPdfAccumulator;

            #[inline(always)]
            fn $operatorfunc($self, $other: &$othertype) -> SpectralPdfAccumulator {
                $resultref
            }
        }
    };
}

macro_rules! impl_spectral_pdf_aggregate_variant_assign {
    ($operatortrait:ident,$operatorfunc:ident,$othertype:ty; $self:ident,$other:ident => $resultref:block , $result:block) => {
        impl $operatortrait<&$othertype> for SpectralPdfAccumulator
        {
            #[inline(always)]
            fn $operatorfunc(&mut $self, $other: &$othertype) {
                $resultref
            }
        }

        impl $operatortrait<$othertype> for SpectralPdfAccumulator
        {
            #[inline(always)]
            fn $operatorfunc(&mut $self, $other: $othertype) {
                $result
            }
        }
    };
}

#[cfg(feature = "spectral")]
impl_spectral_pdf_aggregate_variant!(Mul, mul, SpectralPdfAccumulator; self, other =>
    {SpectralPdfAccumulator(self.0.component_mul(&other.0))},
    {SpectralPdfAccumulator(self.0.component_mul(&other.0))}
);

#[cfg(feature = "spectral")]
impl_spectral_pdf_aggregate_variant!(Mul, mul, SpectralPdf; self, other =>
    {SpectralPdfAccumulator(self.0.component_mul(&(other / other[0]).0) )},
    {SpectralPdfAccumulator(self.0.component_mul(&(other / other[0]).0) )}
);

#[cfg(feature = "spectral")]
impl_spectral_pdf_aggregate_variant_assign!(MulAssign, mul_assign, SpectralPdfAccumulator;self, other =>
    {self.0.component_mul_assign(&other.0)},
    {self.0.component_mul_assign(&other.0)}
);

#[cfg(feature = "spectral")]
impl_spectral_pdf_aggregate_variant_assign!(MulAssign, mul_assign, SpectralPdf;self, other =>
    {self.0.component_mul_assign(&(other / other[0]).0)},
    {self.0.component_mul_assign(&(other / other[0]).0)}
);

#[cfg(feature = "rgb")]
impl_spectral_pdf_aggregate_variant!(Mul, mul, SpectralPdfAccumulator; self, _other =>
    {self},
    {self}
);

#[cfg(feature = "rgb")]
impl_spectral_pdf_aggregate_variant_assign!(MulAssign, mul_assign, SpectralPdfAccumulator;self, _other =>
    {},
    {}
);

#[cfg(feature = "rgb")]
impl_spectral_pdf_aggregate_variant!(Mul, mul, SpectralPdf; self, _other =>
    {self},
    {self}
);

#[cfg(feature = "rgb")]
impl_spectral_pdf_aggregate_variant_assign!(MulAssign, mul_assign, SpectralPdf; self, _other =>
    {},
    {}
);

#[cfg(feature = "spectral")]
#[test]
fn spectral_pdf_aggregate() {
    use approx::abs_diff_eq;

    let mut spectral_acc = SpectralPdfAccumulator::new();
    spectral_acc *= SpectralPdf::from(0.2);

    assert!(abs_diff_eq!(
        spectral_acc.0,
        SpectralPdfAccumulator::new().0
    ));

    if SPECTRUM_SAMPLES == 4 {
        let mut spectral_acc = SpectralPdfAccumulator::new();

        let spectral_pdf_1 = SpectralPdf::from(0.2);
        spectral_acc = spectral_acc * spectral_pdf_1;

        let spectral_pdf_2 = SpectralPdf::from_slice(&[0.5, 0.2, 0.0, 0.0]);
        spectral_acc *= spectral_pdf_2;

        assert!(abs_diff_eq!(
            spectral_acc.0,
            SpectralPdf::from_slice(&[0.5 / 0.5, 0.2 / 0.5, 0.0, 0.0]).0
        ));
    }
}

#[cfg(feature = "rgb")]
#[test]
fn spectral_pdf_aggregate() {
    let mut spectral_pdf = SpectralPdfAccumulator::new();
    spectral_pdf *= SpectralPdf::from(0.2);

    assert_eq!(spectral_pdf, SpectralPdfAccumulator::new());

    let mut spectral_pdf = SpectralPdfAccumulator::new();
    spectral_pdf *= SpectralPdf::from(0.5);

    assert_eq!(spectral_pdf, SpectralPdfAccumulator::new());
}
