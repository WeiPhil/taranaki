pub mod cie;
pub mod rgb;
#[cfg(feature = "spectral")]
pub mod smits;
pub mod spectralpdf;
pub mod wavelengths;

pub use crate::base::vector::Zero;

use crate::base::{color, vector::Color3f, Float};
use approx::AbsDiffEq;
use na::*;
use std::ops::*;

use self::cie::{cie_lerp, CIE_X, CIE_Y, CIE_Y_NORMALISATION, CIE_Z};
#[cfg(feature = "spectral")]
use self::rgb::RgbSpectrumType;
#[cfg(feature = "spectral")]
use self::smits::smits_uplift;

pub use self::spectralpdf::{SpectralPdf, SpectralPdfAccumulator};
pub use self::wavelengths::{
    SampledWavelengths, Wavelengths, MAX_WAVELENGTH, MIN_WAVELENGTH, WAVELENGTH_RANGE,
};

pub const SPECTRUM_SAMPLES: usize = if cfg!(feature = "rgb") { 3 } else { 4 };
pub const INV_SPECTRUM_SAMPLES: Float = 1.0 / SPECTRUM_SAMPLES as Float;

pub type Spectrum = GenericSpectrum<SPECTRUM_SAMPLES>;

/// Implementation of different conversion to and from a spectrum
#[cfg(feature = "rgb")]
impl Spectrum {
    pub fn to_xyz(self) -> Color3f {
        color::rgb_to_xyz(&Color3f::from_data(self.0.data))
    }

    /// Converts an rgb spectrum to xyz assuming it was sampled at the given wavelenghts.
    pub fn to_xyz_at_sampled_wavelengths(&self, wavelengths: &SampledWavelengths) -> Color3f {
        // Compute a Riemann sum
        let mut xyz = Color3f::zeros();
        for i in 0..SPECTRUM_SAMPLES {
            xyz.x += self[i] * cie_lerp(&CIE_X, wavelengths[i] as f64);
            xyz.y += self[i] * cie_lerp(&CIE_Y, wavelengths[i] as f64);
            xyz.z += self[i] * cie_lerp(&CIE_Z, wavelengths[i] as f64);
        }

        // We rescale by the inverse of the integrated luminance Y to ensure that
        // a unit-valued spectrum integrates to unit luminance
        xyz *= CIE_Y_NORMALISATION;

        xyz
    }

    pub fn to_rgb(self) -> Color3f {
        Color3f::from_data(self.0.data)
    }

    /// Converts the spectrum to rgb assuming it was sampled at the given wavelenghts.
    pub fn to_rgb_at_sampled_wavelengths(&self, wavelengths: &SampledWavelengths) -> Color3f {
        color::xyz_to_rgb(&self.to_xyz_at_sampled_wavelengths(wavelengths))
    }

    pub fn from_rgb(rgb: &Color3f) -> Self {
        Self::from_data(rgb.data)
    }

    pub fn from_rgb_slice(rgb: &[Float]) -> Self {
        Self::from_slice(rgb)
    }

    pub fn from_xyz(xyz: &Color3f) -> Self {
        Self::from_data(color::xyz_to_rgb(xyz).data)
    }

    pub fn from_xyz_slice(_xyz: &Color3f) -> Self {
        todo!()
    }

    pub fn to_luminance(self) -> Float {
        self.to_xyz().y
    }
}

#[cfg(feature = "spectral")]
impl Spectrum {
    pub fn from_xyz(
        xyz: &Color3f,
        wavelengths: &SampledWavelengths,
        spectrum_type: RgbSpectrumType,
    ) -> Self {
        Self::from_xyz_slice(xyz.as_slice(), wavelengths, spectrum_type)
    }

    pub fn from_xyz_slice(
        xyz: &[Float],
        wavelengths: &SampledWavelengths,
        spectrum_type: RgbSpectrumType,
    ) -> Self {
        Self::from_rgb(&color::xyz_slice_to_rgb(xyz), wavelengths, spectrum_type)
    }

    pub fn from_rgb(
        rgb: &Color3f,
        wavelengths: &SampledWavelengths,
        spectrum_type: RgbSpectrumType,
    ) -> Self {
        Self::from_rgb_slice(rgb.as_slice(), wavelengths, spectrum_type)
    }

    pub fn from_rgb_slice(
        rgb: &[Float],
        wavelengths: &SampledWavelengths,
        spectrum_type: RgbSpectrumType,
    ) -> Self {
        smits_uplift(rgb, wavelengths, spectrum_type)
    }

    pub fn to_xyz(self, wavelengths: &SampledWavelengths) -> Color3f {
        // Compute a Riemann sum
        let mut xyz = Color3f::zeros();
        for i in 0..SPECTRUM_SAMPLES {
            xyz.x += self[i] * cie_lerp(&CIE_X, wavelengths[i] as f64);
            xyz.y += self[i] * cie_lerp(&CIE_Y, wavelengths[i] as f64);
            xyz.z += self[i] * cie_lerp(&CIE_Z, wavelengths[i] as f64);
        }

        // We rescale by the inverse of the integrated luminance Y to ensure that
        // a unit-valued spectrum integrates to unit luminance
        xyz *= CIE_Y_NORMALISATION;

        xyz
    }

    pub fn to_rgb(self, wavelengths: &SampledWavelengths) -> Color3f {
        color::xyz_to_rgb(&self.to_xyz(wavelengths))
    }

    pub fn to_luminance(self, wavelengths: &SampledWavelengths) -> Float {
        let mut y = 0.0;
        for i in 0..SPECTRUM_SAMPLES {
            y += self[i] * cie_lerp(&CIE_Y, wavelengths[i] as f64);
        }
        y *= CIE_Y_NORMALISATION;

        y
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GenericSpectrum<const N: usize>(OVector<Float, Const<N>>);

impl<const N: usize> From<Float> for GenericSpectrum<N> {
    fn from(value: Float) -> Self {
        GenericSpectrum::repeat(value)
    }
}

impl<'a, const N: usize> IntoIterator for &'a GenericSpectrum<N> {
    type Item = <&'a OVector<Float, Const<N>> as IntoIterator>::Item;
    type IntoIter = <&'a OVector<Float, Const<N>> as IntoIterator>::IntoIter;
    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<'a, const N: usize> IntoIterator for &'a mut GenericSpectrum<N> {
    type Item = <&'a mut OVector<Float, Const<N>> as IntoIterator>::Item;
    type IntoIter = <&'a mut OVector<Float, Const<N>> as IntoIterator>::IntoIter;
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter_mut()
    }
}

impl<const N: usize> GenericSpectrum<N> {
    /// Creates a GenericSpecturm with only the first component non-zero, this is
    /// equivalent to GenericSpectrum<N>::single(value,0)
    #[inline(always)]
    pub fn first(value: Float) -> GenericSpectrum<N> {
        GenericSpectrum::single(value, 0)
    }

    /// Creates a GenericSpectrum with only the i'th channel set to a value and the rest set to 0
    #[inline(always)]
    pub fn single(value: Float, channel: usize) -> GenericSpectrum<N> {
        let mut single = GenericSpectrum::zero();
        single[channel] = value;
        single
    }

    pub fn from_slice(slice: &[Float]) -> GenericSpectrum<N> {
        GenericSpectrum(SVector::from_fn(|i, _| slice[i]))
    }

    pub fn from_data(data: ArrayStorage<Float, N, 1>) -> GenericSpectrum<N> {
        GenericSpectrum(OVector::from_array_storage(data))
    }

    pub fn repeat(value: Float) -> GenericSpectrum<N> {
        GenericSpectrum(SVector::repeat(value))
    }

    pub fn sum(&self) -> Float {
        self.0.sum()
    }

    pub fn mean(&self) -> Float {
        self.0.mean()
    }

    pub fn sqrt(&self) -> GenericSpectrum<N> {
        GenericSpectrum(self.0.map(Float::sqrt))
    }

    pub fn exp(&self) -> GenericSpectrum<N> {
        GenericSpectrum(self.0.map(Float::exp))
    }

    pub fn sin(&self) -> GenericSpectrum<N> {
        GenericSpectrum(self.0.map(Float::sin))
    }

    pub fn cos(&self) -> GenericSpectrum<N> {
        GenericSpectrum(self.0.map(Float::cos))
    }

    pub fn tan(&self) -> GenericSpectrum<N> {
        GenericSpectrum(self.0.map(Float::tan))
    }

    pub fn cosh(&self) -> GenericSpectrum<N> {
        GenericSpectrum(self.0.map(Float::cosh))
    }

    pub fn tanh(&self) -> GenericSpectrum<N> {
        GenericSpectrum(self.0.map(Float::tanh))
    }

    pub fn sinh(&self) -> GenericSpectrum<N> {
        GenericSpectrum(self.0.map(Float::sinh))
    }

    pub fn atanh(&self) -> GenericSpectrum<N> {
        GenericSpectrum(self.0.map(Float::atanh))
    }

    pub fn recip(&self) -> GenericSpectrum<N> {
        GenericSpectrum(self.0.map(Float::recip))
    }

    pub fn abs(&self) -> GenericSpectrum<N> {
        GenericSpectrum(self.0.map(Float::abs))
    }

    pub fn min(&self) -> Float {
        self.0.min()
    }

    pub fn max(&self) -> Float {
        self.0.max()
    }

    pub fn clamp(&self, min: Float, max: Float) -> GenericSpectrum<N> {
        GenericSpectrum(self.0.map(|value| Float::clamp(value, min, max)))
    }

    pub fn is_finite(&self) -> bool {
        self.0
            .fold(true, |res, value| res && Float::is_finite(value))
    }

    pub fn is_nan(&self) -> bool {
        self.0.fold(true, |res, value| res && Float::is_nan(value))
    }

    pub fn is_infinite(&self) -> bool {
        self.0
            .fold(true, |res, value| res && Float::is_infinite(value))
    }

    pub fn data(&self) -> &ArrayStorage<Float, N, 1> {
        &self.0.data
    }
}

impl<const N: usize> AbsDiffEq for GenericSpectrum<N> {
    type Epsilon = Float;

    fn default_epsilon() -> Float {
        OVector::<Float, Const<N>>::default_epsilon()
    }

    fn abs_diff_eq(&self, rhs: &GenericSpectrum<N>, epsilon: Self::Epsilon) -> bool {
        approx::abs_diff_eq!(&self.0, &rhs.0, epsilon = epsilon)
    }
}

impl<const N: usize> Zero for GenericSpectrum<N> {
    #[inline(always)]
    fn zero() -> Self {
        GenericSpectrum(SVector::zero())
    }

    #[inline(always)]
    fn is_zero(&self) -> bool {
        self.0.is_zero()
    }
}

impl<const N: usize> From<SVector<Float, N>> for GenericSpectrum<N> {
    fn from(vec: SVector<Float, N>) -> Self {
        GenericSpectrum(vec)
    }
}

impl<const N: usize> Index<usize> for GenericSpectrum<N> {
    type Output = Float;

    #[inline(always)]
    fn index(&self, index: usize) -> &Self::Output {
        &self.0[index]
    }
}

impl<const N: usize> IndexMut<usize> for GenericSpectrum<N> {
    #[inline(always)]
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.0[index]
    }
}

macro_rules! impl_generic_spectrum_variant {
    ($operatortrait:ident,$operatorfunc:ident,$othertype:ty; $self:ident,$other:ident => $resultref:block , $result:block) => {
        impl<const N:usize> $operatortrait<&$othertype> for GenericSpectrum<N>
        {
            type Output = GenericSpectrum<N>;

            #[inline(always)]
            fn $operatorfunc($self, $other: &$othertype) -> Self {
                $resultref
            }
        }

        impl<const N:usize> $operatortrait<$othertype> for GenericSpectrum<N>
        {
            type Output = GenericSpectrum<N>;

            #[inline(always)]
            fn $operatorfunc($self, $other: $othertype) -> Self {
                $result
            }
        }

        impl<const N:usize> $operatortrait<$othertype> for &GenericSpectrum<N>
        {
            type Output = GenericSpectrum<N>;

            #[inline(always)]
            fn $operatorfunc($self, $other: $othertype) -> GenericSpectrum<N> {
                $result
            }
        }

        impl<const N:usize> $operatortrait<&$othertype> for &GenericSpectrum<N>
        {
            type Output = GenericSpectrum<N>;

            #[inline(always)]
            fn $operatorfunc($self, $other: &$othertype) -> GenericSpectrum<N> {
                $resultref
            }
        }
    };
}

macro_rules! impl_generic_spectrum_variant_assign {
    ($operatortrait:ident,$operatorfunc:ident,$othertype:ty; $self:ident,$other:ident => $resultref:block , $result:block) => {
        impl<const N:usize> $operatortrait<&$othertype> for GenericSpectrum<N>
        {
            #[inline(always)]
            fn $operatorfunc(&mut $self, $other: &$othertype) {
                $resultref
            }
        }

        impl<const N:usize> $operatortrait<$othertype> for GenericSpectrum<N>
        {
            #[inline(always)]
            fn $operatorfunc(&mut $self, $other: $othertype) {
                $result
            }
        }
    };
}

/******* Generic Spectrum operations *******/

impl<const N: usize> Neg for GenericSpectrum<N> {
    type Output = Self;
    fn neg(self) -> Self {
        GenericSpectrum(-self.0)
    }
}

impl_generic_spectrum_variant!(Add, add, GenericSpectrum<N>; self, other =>
    {GenericSpectrum(self.0 + other.0)},
    {GenericSpectrum(self.0 + other.0)}
);

impl_generic_spectrum_variant_assign!(AddAssign, add_assign, GenericSpectrum<N>;self, other =>
    {self.0 += &other.0},
    {self.0 += other.0}
);

impl_generic_spectrum_variant!(Mul, mul, GenericSpectrum<N>; self, other =>
    {GenericSpectrum(self.0.component_mul(&other.0))},
    {GenericSpectrum(self.0.component_mul(&other.0))}
);

impl_generic_spectrum_variant_assign!(MulAssign, mul_assign, GenericSpectrum<N>;self, other =>
    {self.0.component_mul_assign(&other.0)},
    {self.0.component_mul_assign(&other.0)}
);

impl_generic_spectrum_variant!(Div, div, GenericSpectrum<N>; self, other =>
    {GenericSpectrum(self.0.component_div(&other.0))},
    {GenericSpectrum(self.0.component_div(&other.0))}
);

impl_generic_spectrum_variant_assign!(DivAssign, div_assign, GenericSpectrum<N>;self, other =>
    {self.0.component_div_assign(&other.0)},
    {self.0.component_div_assign(&other.0)}
);

impl_generic_spectrum_variant!(Sub, sub, GenericSpectrum<N>; self, other =>
    {GenericSpectrum(self.0 - other.0)},
    {GenericSpectrum(self.0 - other.0)}
);

impl_generic_spectrum_variant_assign!(SubAssign, sub_assign, GenericSpectrum<N>;self, other =>
    {self.0 -= &other.0},
    {self.0 -= other.0}
);

/******* Float related operations *******/

impl_generic_spectrum_variant!(Mul, mul, Float; self, other =>
    {GenericSpectrum(self.0 * *other)},
    {GenericSpectrum(self.0 * other)}
);

impl_generic_spectrum_variant!(Div, div, Float; self, other =>
    {GenericSpectrum(self.0 / *other)},
    {GenericSpectrum(self.0 / other)}
);

impl_generic_spectrum_variant!(Add, add, Float; self, other =>
    {GenericSpectrum(self.0.map(|value| value + other))},
    {GenericSpectrum(self.0.map(|value| value + other))}
);

impl_generic_spectrum_variant!(Sub, sub, Float; self, other =>
    {GenericSpectrum(self.0.map(|value| value - other))},
    {GenericSpectrum(self.0.map(|value| value - other))}
);

impl_generic_spectrum_variant_assign!(MulAssign, mul_assign, Float; self, other =>
    {self.0 *= *other},
    {self.0 *= other}
);

impl_generic_spectrum_variant_assign!(DivAssign, div_assign, Float; self, other =>
    {self.0 /= *other},
    {self.0 /= other}
);

impl_generic_spectrum_variant_assign!(AddAssign, add_assign, Float; self, other =>
    {self.0.iter_mut().for_each(|value| *value += *other)},
    {self.0.iter_mut().for_each(|value| *value += other)}
);

impl_generic_spectrum_variant_assign!(SubAssign, sub_assign, Float; self, other =>
    {self.0.iter_mut().for_each(|value| *value -= *other)},
    {self.0.iter_mut().for_each(|value| *value -= other)}
);

/******* LHS Float related operations *******/

macro_rules! impl_generic_spectrum_lhs_float {
    ($operatortrait:ident,$operatorfunc:ident; $self:ident,$other:ident => $result:block) => {
        impl<const N:usize> $operatortrait<&GenericSpectrum<N>> for Float
        {
            type Output = GenericSpectrum<N>;

            #[inline(always)]
            fn $operatorfunc($self, $other: &GenericSpectrum<N>) -> GenericSpectrum<N> {
                $result
            }
        }

        impl<const N:usize> $operatortrait<GenericSpectrum<N>> for Float
        {
            type Output = GenericSpectrum<N>;

            #[inline(always)]
            fn $operatorfunc($self, $other: GenericSpectrum<N>) -> GenericSpectrum<N> {
                $result
            }
        }
    };
}

impl_generic_spectrum_lhs_float!(Mul, mul; self, other =>
    {GenericSpectrum(other.0.map(|value| self * value))}
);

impl_generic_spectrum_lhs_float!(Div, div; self, other =>
    {GenericSpectrum(other.0.map(|value| self / value))}
);

#[test]
fn spectrum_add_sub_mul_div() {
    use approx::abs_diff_eq;

    let a = GenericSpectrum::<3>::from_slice(&[0.0, -0.3, 0.1]);
    let b = GenericSpectrum::<3>::from_slice(&[0.1, 0.2, 0.4]);

    assert!(abs_diff_eq!(
        a + b,
        GenericSpectrum::<3>::from_slice(&[0.1, -0.1, 0.5])
    ));
    assert!(abs_diff_eq!(
        a - b,
        GenericSpectrum::<3>::from_slice(&[-0.1, -0.5, -0.3])
    ));
    assert!(abs_diff_eq!(
        a / b,
        GenericSpectrum::<3>::from_slice(&[0.0, -1.5, 0.25])
    ));
    assert!(abs_diff_eq!(
        a * b,
        GenericSpectrum::<3>::from_slice(&[0.0, -0.06, 0.04])
    ));
}

#[test]
fn spectrum_assign_add_sub_mul_div() {
    use approx::abs_diff_eq;

    let mut a = GenericSpectrum::<3>::from_slice(&[0.0, -0.3, 0.1]);
    a += GenericSpectrum::<3>::from_slice(&[0.1, 0.2, 0.4]);

    assert!(abs_diff_eq!(
        a,
        GenericSpectrum::<3>::from_slice(&[0.1, -0.1, 0.5])
    ));

    let mut a = GenericSpectrum::<3>::from_slice(&[0.0, -0.3, 0.1]);
    a -= GenericSpectrum::<3>::from_slice(&[0.1, 0.2, 0.4]);

    assert!(abs_diff_eq!(
        a,
        GenericSpectrum::<3>::from_slice(&[-0.1, -0.5, -0.3])
    ));

    let mut a = GenericSpectrum::<3>::from_slice(&[0.0, -0.3, 0.1]);
    a /= GenericSpectrum::<3>::from_slice(&[0.1, 0.2, 0.4]);

    assert!(abs_diff_eq!(
        a,
        GenericSpectrum::<3>::from_slice(&[0.0, -1.5, 0.25])
    ));

    let mut a = GenericSpectrum::<3>::from_slice(&[0.0, -0.3, 0.1]);
    a *= GenericSpectrum::<3>::from_slice(&[0.1, 0.2, 0.4]);

    assert!(abs_diff_eq!(
        a,
        GenericSpectrum::<3>::from_slice(&[0.0, -0.06, 0.04])
    ));
}

#[test]
fn spectrum_lhs_mul_div() {
    use approx::abs_diff_eq;

    let mut a = GenericSpectrum::<3>::from_slice(&[0.2, -0.4, 0.1]);
    a = 1.0 / a;

    assert!(abs_diff_eq!(
        a,
        GenericSpectrum::<3>::from_slice(&[5.0, -2.5, 10.0])
    ));

    let mut a = GenericSpectrum::<3>::from_slice(&[0.2, -0.4, 0.1]);
    a = 2.0 * a;

    assert!(abs_diff_eq!(
        a,
        GenericSpectrum::<3>::from_slice(&[0.4, -0.8, 0.2])
    ));
}

#[test]
fn spectrum_rhs_mul_div() {
    use approx::abs_diff_eq;

    let mut a = GenericSpectrum::<3>::from_slice(&[0.2, -0.4, 0.1]);
    a = a / 2.0;

    assert!(abs_diff_eq!(
        a,
        GenericSpectrum::<3>::from_slice(&[0.1, -0.2, 0.05])
    ));

    let mut a = GenericSpectrum::<3>::from_slice(&[0.2, -0.4, 0.1]);
    a = a * 2.0;

    assert!(abs_diff_eq!(
        a,
        GenericSpectrum::<3>::from_slice(&[0.4, -0.8, 0.2])
    ));
}
