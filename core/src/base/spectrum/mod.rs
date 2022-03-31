pub mod cie;

#[cfg(feature = "spectral")]
pub mod smits;
pub mod spectralpdf;
pub mod wavelengths;

pub use crate::base::vector::Zero;

pub use self::{spectralpdf::*, wavelengths::*};

use self::cie::{cie_lerp, CIE_X, CIE_Y, CIE_Y_NORMALISATION, CIE_Z};
use crate::base::{color, vector::Color3f, Float, FloatTrait, ScalarFloat};
use approx::AbsDiffEq;
use na::{
    ArrayStorage, ClosedAdd, ClosedDiv, ClosedMul, ClosedSub, SVector, Scalar, SimdPartialOrd,
    SimdValue,
};
use serde::{Deserialize, Serialize};
use std::ops::*;

#[cfg(feature = "spectral")]
use self::smits::smits_uplift;

pub const SPECTRUM_SAMPLES: usize = if cfg!(feature = "rgb") { 3 } else { 4 };
pub const INV_SPECTRUM_SAMPLES: ScalarFloat = 1.0 / SPECTRUM_SAMPLES as ScalarFloat;

pub type Spectrum = GenericSpectrum<ScalarFloat, SPECTRUM_SAMPLES>;

#[derive(Clone, Debug, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SpectrumType {
    Reflectance,
    Illuminant,
}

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
            xyz.x += self[i] * cie_lerp(&CIE_X, wavelengths[i]);
            xyz.y += self[i] * cie_lerp(&CIE_Y, wavelengths[i]);
            xyz.z += self[i] * cie_lerp(&CIE_Z, wavelengths[i]);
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

    pub fn from_rgb_slice<F: Copy + Into<ScalarFloat>>(rgb: &[F]) -> Self {
        Self::from_slice(rgb)
    }

    pub fn from_xyz(xyz: &Color3f) -> Self {
        Self::from_data(color::xyz_to_rgb(xyz).data)
    }

    pub fn from_xyz_slice(_xyz: &Color3f) -> Self {
        todo!()
    }

    pub fn to_luminance(self) -> ScalarFloat {
        self.to_xyz().y
    }
}

#[cfg(feature = "spectral")]
impl Spectrum {
    pub fn from_xyz(
        xyz: &Color3f,
        wavelengths: &SampledWavelengths,
        spectrum_type: SpectrumType,
    ) -> Self {
        Self::from_xyz_slice(xyz.as_slice(), wavelengths, spectrum_type)
    }

    pub fn from_xyz_slice(
        xyz: &[ScalarFloat],
        wavelengths: &SampledWavelengths,
        spectrum_type: SpectrumType,
    ) -> Self {
        Self::from_rgb(&color::xyz_slice_to_rgb(xyz), wavelengths, spectrum_type)
    }

    pub fn from_rgb(
        rgb: &Color3f,
        wavelengths: &SampledWavelengths,
        spectrum_type: SpectrumType,
    ) -> Self {
        Self::from_rgb_slice(rgb.as_slice(), wavelengths, spectrum_type)
    }

    pub fn from_rgb_slice<F: Copy + Into<ScalarFloat>>(
        rgb: &[F],
        wavelengths: &SampledWavelengths,
        spectrum_type: SpectrumType,
    ) -> Self {
        smits_uplift(rgb, wavelengths, spectrum_type)
    }

    pub fn to_xyz(self, wavelengths: &SampledWavelengths) -> Color3f {
        // Compute a Riemann sum
        let mut xyz = Color3f::zeros();
        for i in 0..SPECTRUM_SAMPLES {
            xyz.x += self[i] * cie_lerp(&CIE_X, wavelengths[i]);
            xyz.y += self[i] * cie_lerp(&CIE_Y, wavelengths[i]);
            xyz.z += self[i] * cie_lerp(&CIE_Z, wavelengths[i]);
        }

        // We rescale by the inverse of the integrated luminance Y to ensure that
        // a unit-valued spectrum integrates to unit luminance
        xyz *= CIE_Y_NORMALISATION;

        xyz
    }

    pub fn to_rgb(self, wavelengths: &SampledWavelengths) -> Color3f {
        color::xyz_to_rgb(&self.to_xyz(wavelengths))
    }

    pub fn to_luminance(self, wavelengths: &SampledWavelengths) -> ScalarFloat {
        let mut y = ScalarFloat::from(0.0);
        for i in 0..SPECTRUM_SAMPLES {
            y += self[i] * cie_lerp(&CIE_Y, wavelengths[i]);
        }
        y *= CIE_Y_NORMALISATION;

        y
    }
}

#[derive(Debug, Clone, Copy)]
pub struct GenericSpectrum<T, const N: usize>(SVector<T, N>);

impl<const N: usize> From<ScalarFloat> for GenericSpectrum<ScalarFloat, N> {
    fn from(value: ScalarFloat) -> Self {
        GenericSpectrum::repeat(value)
    }
}

#[cfg(feature = "forward_autodiff")]
impl<const N: usize> From<ScalarFloat> for GenericSpectrum<ScalarFloat, N> {
    fn from(value: ScalarFloat) -> Self {
        GenericSpectrum::repeat(value)
    }
}

impl<'a, T, const N: usize> IntoIterator for &'a GenericSpectrum<T, N>
where
    &'a SVector<T, N>: IntoIterator,
{
    type Item = <&'a SVector<T, N> as IntoIterator>::Item;
    type IntoIter = <&'a SVector<T, N> as IntoIterator>::IntoIter;
    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<'a, T, const N: usize> IntoIterator for &'a mut GenericSpectrum<T, N>
where
    &'a mut SVector<T, N>: IntoIterator,
{
    type Item = <&'a mut SVector<T, N> as IntoIterator>::Item;
    type IntoIter = <&'a mut SVector<T, N> as IntoIterator>::IntoIter;
    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<T, const N: usize> Index<usize> for GenericSpectrum<T, N> {
    type Output = T;

    #[inline(always)]
    fn index(&self, index: usize) -> &Self::Output {
        &self.0[index]
    }
}

impl<T, const N: usize> IndexMut<usize> for GenericSpectrum<T, N> {
    #[inline(always)]
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.0[index]
    }
}

impl<T: Scalar + Zero, const N: usize> GenericSpectrum<T, N> {
    /// Creates a GenericSpecturm with only the first component non-zero, this is
    /// equivalent to GenericSpectrum<T,N>::single(value,0)
    #[inline(always)]
    pub fn first<F: Into<T>>(value: F) -> GenericSpectrum<T, N> {
        GenericSpectrum::single::<T>(value.into(), 0)
    }

    #[inline(always)]
    pub fn zeros() -> GenericSpectrum<T, N> {
        GenericSpectrum(SVector::<T, N>::zeros())
    }

    /// Creates a GenericSpectrum with only the i'th channel set to a value and the rest set to 0
    #[inline(always)]
    pub fn single<F: Into<T>>(value: F, channel: usize) -> GenericSpectrum<T, N> {
        let mut single = GenericSpectrum::<T, N>(SVector::<T, N>::zeros());
        single.0[channel] = value.into();
        single
    }
}

impl<T: Scalar, const N: usize> GenericSpectrum<T, N> {
    pub fn from_slice<F: Copy + Into<T>>(slice: &[F]) -> GenericSpectrum<T, N> {
        GenericSpectrum(SVector::from_fn(|i, _| slice[i].into()))
    }

    pub fn from_data(data: ArrayStorage<T, N, 1>) -> GenericSpectrum<T, N> {
        GenericSpectrum(SVector::from_array_storage(data))
    }

    pub fn repeat<F: Into<T>>(value: F) -> GenericSpectrum<T, N> {
        GenericSpectrum(SVector::repeat(value))
    }
}

impl<T, const N: usize> GenericSpectrum<T, N>
where
    T: Div<ScalarFloat, Output = T> + na::ClosedAdd + Zero + Scalar + FloatTrait,
{
    pub fn mean(&self) -> T {
        self.0.sum() / (N as ScalarFloat)
    }

    pub fn sum(&self) -> T {
        self.0.sum()
    }
}

impl<T: Scalar + FloatTrait, const N: usize> GenericSpectrum<T, N> {
    pub fn sqrt(&self) -> GenericSpectrum<T, N> {
        GenericSpectrum(self.0.map(FloatTrait::sqrt))
    }

    pub fn exp(&self) -> GenericSpectrum<T, N> {
        GenericSpectrum(self.0.map(FloatTrait::exp))
    }

    pub fn sin(&self) -> GenericSpectrum<T, N> {
        GenericSpectrum(self.0.map(FloatTrait::sin))
    }

    pub fn cos(&self) -> GenericSpectrum<T, N> {
        GenericSpectrum(self.0.map(FloatTrait::cos))
    }

    pub fn tan(&self) -> GenericSpectrum<T, N> {
        GenericSpectrum(self.0.map(FloatTrait::tan))
    }

    pub fn cosh(&self) -> GenericSpectrum<T, N> {
        GenericSpectrum(self.0.map(FloatTrait::cosh))
    }

    pub fn tanh(&self) -> GenericSpectrum<T, N> {
        GenericSpectrum(self.0.map(FloatTrait::tanh))
    }

    pub fn sinh(&self) -> GenericSpectrum<T, N> {
        GenericSpectrum(self.0.map(FloatTrait::sinh))
    }

    pub fn atanh(&self) -> GenericSpectrum<T, N> {
        GenericSpectrum(self.0.map(FloatTrait::atanh))
    }

    pub fn recip(&self) -> GenericSpectrum<T, N> {
        GenericSpectrum(self.0.map(FloatTrait::recip))
    }

    pub fn abs(&self) -> GenericSpectrum<T, N> {
        GenericSpectrum(self.0.map(FloatTrait::abs))
    }

    pub fn clamp(&self, min: T, max: T) -> GenericSpectrum<T, N> {
        GenericSpectrum(self.0.map(|value| T::min(T::max(value, min), max)))
    }

    pub fn is_finite(&self) -> bool {
        self.0
            .fold(true, |res, value| res && FloatTrait::is_finite(value))
    }

    pub fn is_nan(&self) -> bool {
        self.0
            .fold(true, |res, value| res && FloatTrait::is_nan(value))
    }

    pub fn is_infinite(&self) -> bool {
        self.0
            .fold(true, |res, value| res && FloatTrait::is_infinite(value))
    }

    pub fn data(&self) -> &ArrayStorage<T, N, 1> {
        &self.0.data
    }
}

impl<T: Scalar + SimdPartialOrd + SimdValue<Element = T> + Zero + PartialOrd, const N: usize>
    GenericSpectrum<T, N>
{
    pub fn min(&self) -> T {
        self.0.min()
    }

    pub fn max(&self) -> T {
        self.0.max()
    }
}

impl<T: Scalar, const N: usize> PartialEq for GenericSpectrum<T, N> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl<T, const N: usize> AbsDiffEq for GenericSpectrum<T, N>
where
    <T as AbsDiffEq>::Epsilon: Clone,
    T: Scalar + AbsDiffEq,
{
    type Epsilon = T::Epsilon;

    fn default_epsilon() -> Self::Epsilon {
        T::default_epsilon()
    }

    fn abs_diff_eq(&self, rhs: &GenericSpectrum<T, N>, epsilon: Self::Epsilon) -> bool {
        approx::abs_diff_eq!(&self.0, &rhs.0, epsilon = epsilon)
    }
}

impl<T, const N: usize> Zero for GenericSpectrum<T, N>
where
    T: Copy + Scalar + Zero + ClosedAdd + ClosedMul + ClosedDiv + ClosedSub,
    SVector<T, N>: Zero,
{
    #[inline(always)]
    fn zero() -> Self {
        GenericSpectrum(SVector::zero())
    }

    #[inline(always)]
    fn is_zero(&self) -> bool {
        self.0.is_zero()
    }
}

macro_rules! impl_generic_spectrum_ops {
    ($operatortrait:ident,$operatorfunc:ident; $self:ident,$other:ident => $result:block) => {
        impl<T, const N:usize> $operatortrait<&GenericSpectrum<T,N>> for GenericSpectrum<T,N>
        where
            T: Copy + Scalar + ClosedAdd + ClosedMul + ClosedDiv + ClosedSub,
        {
            type Output = GenericSpectrum<T,N>;

            #[inline(always)]
            fn $operatorfunc($self, $other: &GenericSpectrum<T,N>) -> Self {
                $result
            }
        }

        impl<T, const N:usize> $operatortrait<GenericSpectrum<T,N>> for GenericSpectrum<T,N>
        where
            T: Copy + Scalar + ClosedAdd + ClosedMul + ClosedDiv + ClosedSub,
        {
            type Output = GenericSpectrum<T,N>;

            #[inline(always)]
            fn $operatorfunc($self, $other: GenericSpectrum<T,N>) -> Self {
                $result
            }
        }

        impl<T, const N:usize> $operatortrait<GenericSpectrum<T,N>> for &GenericSpectrum<T,N>
        where
            T: Copy + Scalar + ClosedAdd + ClosedMul + ClosedDiv + ClosedSub,
        {
            type Output = GenericSpectrum<T,N>;

            #[inline(always)]
            fn $operatorfunc($self, $other: GenericSpectrum<T,N>) -> GenericSpectrum<T,N> {
                $result
            }
        }

        impl<T, const N:usize> $operatortrait<&GenericSpectrum<T,N>> for &GenericSpectrum<T,N>
        where
            T: Copy + Scalar + ClosedAdd + ClosedMul + ClosedDiv + ClosedSub,
        {
            type Output = GenericSpectrum<T,N>;

            #[inline(always)]
            fn $operatorfunc($self, $other: &GenericSpectrum<T,N>) -> GenericSpectrum<T,N> {
                $result
            }
        }
    };
}

macro_rules! impl_generic_spectrum_assign_ops {
    ($operatortrait:ident,$operatorfunc:ident; $self:ident,$other:ident => $result:block) => {
        impl<T, const N:usize> $operatortrait<&GenericSpectrum<T,N>> for GenericSpectrum<T,N>
        where
            T : Copy + Scalar + ClosedAdd + ClosedMul + ClosedDiv + ClosedSub,
        {
            #[inline(always)]
            fn $operatorfunc(&mut $self, $other: &GenericSpectrum<T,N>) {
                $result
            }
        }

        impl<T, const N:usize> $operatortrait<GenericSpectrum<T,N>> for GenericSpectrum<T,N>
        where
            T : Copy + Scalar + ClosedAdd + ClosedMul + ClosedDiv + ClosedSub,
        {
            #[inline(always)]
            fn $operatorfunc(&mut $self, $other: GenericSpectrum<T,N>) {
                $result
            }
        }
    };
}

macro_rules! impl_generic_spectrum_ops_for_scalar {
    ($operatortrait:ident,$operatorfunc:ident; $self:ident,$other:ident => $result_ref:block, $result:block) => {
        impl<const N:usize> $operatortrait<&ScalarFloat> for GenericSpectrum<ScalarFloat,N>
        {
            type Output = GenericSpectrum<ScalarFloat,N>;

            #[inline(always)]
            fn $operatorfunc($self, $other: &ScalarFloat) -> Self {
                $result_ref
            }
        }

        impl<const N:usize> $operatortrait<ScalarFloat> for GenericSpectrum<ScalarFloat,N>
        {
            type Output = GenericSpectrum<ScalarFloat,N>;

            #[inline(always)]
            fn $operatorfunc($self, $other: ScalarFloat) -> Self {
                $result
            }
        }

        impl<const N:usize> $operatortrait<ScalarFloat> for &GenericSpectrum<ScalarFloat,N>
        {
            type Output = GenericSpectrum<ScalarFloat,N>;

            #[inline(always)]
            fn $operatorfunc($self, $other: ScalarFloat) -> GenericSpectrum<ScalarFloat,N> {
                $result
            }
        }

        impl<const N:usize> $operatortrait<&ScalarFloat> for &GenericSpectrum<ScalarFloat,N>
        {
            type Output = GenericSpectrum<ScalarFloat,N>;

            #[inline(always)]
            fn $operatorfunc($self, $other: &ScalarFloat) -> GenericSpectrum<ScalarFloat,N> {
                $result_ref
            }
        }

        #[cfg(feature = "forward_autodiff")]
        impl<const N:usize> $operatortrait<&ScalarFloat> for GenericSpectrum<ScalarFloat,N>
        {
            type Output = GenericSpectrum<ScalarFloat,N>;

            #[inline(always)]
            fn $operatorfunc($self, $other: &ScalarFloat) -> Self {
                $result_ref
            }
        }

        #[cfg(feature = "forward_autodiff")]
        impl<const N:usize> $operatortrait<ScalarFloat> for GenericSpectrum<ScalarFloat,N>
        {
            type Output = GenericSpectrum<ScalarFloat,N>;

            #[inline(always)]
            fn $operatorfunc($self, $other: ScalarFloat) -> Self {
                $result
            }
        }

        #[cfg(feature = "forward_autodiff")]
        impl<const N:usize> $operatortrait<ScalarFloat> for &GenericSpectrum<ScalarFloat,N>
        {
            type Output = GenericSpectrum<ScalarFloat,N>;

            #[inline(always)]
            fn $operatorfunc($self, $other: ScalarFloat) -> GenericSpectrum<ScalarFloat,N> {
                $result
            }
        }

        #[cfg(feature = "forward_autodiff")]
        impl<const N:usize> $operatortrait<&ScalarFloat> for &GenericSpectrum<ScalarFloat,N>
        {
            type Output = GenericSpectrum<ScalarFloat,N>;

            #[inline(always)]
            fn $operatorfunc($self, $other: &ScalarFloat) -> GenericSpectrum<ScalarFloat,N> {
                $result_ref
            }
        }
    };
}

macro_rules! impl_generic_spectrum_assign_ops_for_scalar {
    ($operatortrait:ident,$operatorfunc:ident; $self:ident,$other:ident => $result_ref:block, $result:block) => {
        impl<T, const N:usize> $operatortrait<&T> for GenericSpectrum<T,N>
        where
            T : Copy + Scalar + ClosedAdd + ClosedMul + ClosedDiv + ClosedSub,
        {
            #[inline(always)]
            fn $operatorfunc(&mut $self, $other: &T) {
                $result_ref
            }
        }

        impl<T, const N:usize> $operatortrait<T> for GenericSpectrum<T,N>
        where
            T : Copy + Scalar + ClosedAdd + ClosedMul + ClosedDiv + ClosedSub,
        {
            #[inline(always)]
            fn $operatorfunc(&mut $self, $other: T) {
                $result
            }
        }

        #[cfg(feature = "forward_autodiff")]
        impl<const N:usize> $operatortrait<&ScalarFloat> for GenericSpectrum<ScalarFloat,N>
        {
            #[inline(always)]
            fn $operatorfunc(&mut $self, $other: &ScalarFloat) {
                $result_ref
            }
        }

        #[cfg(feature = "forward_autodiff")]
        impl<const N:usize> $operatortrait<ScalarFloat> for GenericSpectrum<ScalarFloat,N>

        {
            #[inline(always)]
            fn $operatorfunc(&mut $self, $other: ScalarFloat) {
                $result
            }
        }

    };
}

/******* Generic Spectrum operations *******/

impl<T, const N: usize> Neg for GenericSpectrum<T, N>
where
    SVector<T, N>: Neg<Output = SVector<T, N>>,
{
    type Output = Self;
    fn neg(self) -> Self {
        GenericSpectrum(-self.0)
    }
}

impl_generic_spectrum_ops!(Add, add; self, other =>
    {GenericSpectrum(self.0 + other.0)}
);

impl_generic_spectrum_assign_ops!(AddAssign, add_assign;self, other =>
    {self.0 += other.0}
);

impl_generic_spectrum_ops!(Mul, mul; self, other =>
    {GenericSpectrum(self.0.component_mul(&other.0))}
);

impl_generic_spectrum_assign_ops!(MulAssign, mul_assign;self, other =>
    {self.0.component_mul_assign(&other.0)}
);

impl_generic_spectrum_ops!(Div, div; self, other =>
    {GenericSpectrum(self.0.component_div(&other.0))}
);

impl_generic_spectrum_assign_ops!(DivAssign, div_assign;self, other =>
    {self.0.component_div_assign(&other.0)}
);

impl_generic_spectrum_ops!(Sub, sub; self, other =>
    {GenericSpectrum(&self.0 - &other.0)}
);

impl_generic_spectrum_assign_ops!(SubAssign, sub_assign;self, other =>
    {self.0 -= other.0}
);

impl_generic_spectrum_ops_for_scalar!(Mul, mul;self, other =>
    {GenericSpectrum(self.0 * *other)},
    {GenericSpectrum(self.0 * other)}
);

impl_generic_spectrum_ops_for_scalar!(Div, div; self, other =>
    {GenericSpectrum(self.0 / *other)},
    {GenericSpectrum(self.0 / other)}
);

impl_generic_spectrum_ops_for_scalar!(Add, add; self, other =>
    {GenericSpectrum(self.0.map(|e| e + *other))},
    {GenericSpectrum(self.0.map(|e| e + other))}
);

impl_generic_spectrum_ops_for_scalar!(Sub, sub; self, other =>
    {GenericSpectrum(self.0.map(|e| e - *other))},
    {GenericSpectrum(self.0.map(|e| e - other))}
);

impl_generic_spectrum_assign_ops_for_scalar!(MulAssign, mul_assign; self, other =>
    {self.0.iter_mut().for_each(|value| *value *= *other)},
    {self.0.iter_mut().for_each(|value| *value *= other)}
);

impl_generic_spectrum_assign_ops_for_scalar!(DivAssign, div_assign; self, other =>
    {self.0.iter_mut().for_each(|value| *value /= *other)},
    {self.0.iter_mut().for_each(|value| *value /= other)}
);

impl_generic_spectrum_assign_ops_for_scalar!(AddAssign, add_assign; self, other =>
    {self.0.iter_mut().for_each(|value| *value += *other)},
    {self.0.iter_mut().for_each(|value| *value += other)}
);

impl_generic_spectrum_assign_ops_for_scalar!(SubAssign, sub_assign; self, other =>
    {self.0.iter_mut().for_each(|value| *value -= *other)},
    {self.0.iter_mut().for_each(|value| *value -= other)}
);

/******* LHS scalar operations *******/

macro_rules! impl_generic_spectrum_lhs_float {
    ($operatortrait:ident,$operatorfunc:ident; $self:ident,$other:ident => $result:block) => {
        impl<const N:usize> $operatortrait<&GenericSpectrum<ScalarFloat,N>> for ScalarFloat
        {
            type Output = GenericSpectrum<ScalarFloat,N>;

            #[inline(always)]
            fn $operatorfunc($self, $other: &GenericSpectrum<ScalarFloat,N>) -> GenericSpectrum<ScalarFloat,N> {
                $result
            }
        }

        impl<const N:usize> $operatortrait<GenericSpectrum<ScalarFloat,N>> for ScalarFloat
        {
            type Output = GenericSpectrum<ScalarFloat,N>;

            #[inline(always)]
            fn $operatorfunc($self, $other: GenericSpectrum<ScalarFloat,N>) -> GenericSpectrum<ScalarFloat,N> {
                $result
            }
        }

        #[cfg(feature = "forward_autodiff")]
        impl<const N:usize> $operatortrait<&GenericSpectrum<ScalarFloat,N>> for ScalarFloat
        {
            type Output = GenericSpectrum<ScalarFloat,N>;

            #[inline(always)]
            fn $operatorfunc($self, $other: &GenericSpectrum<ScalarFloat,N>) -> GenericSpectrum<ScalarFloat,N> {
                $result
            }
        }

        #[cfg(feature = "forward_autodiff")]
        impl<const N:usize> $operatortrait<GenericSpectrum<ScalarFloat,N>> for ScalarFloat
        {
            type Output = GenericSpectrum<ScalarFloat,N>;

            #[inline(always)]
            fn $operatorfunc($self, $other: GenericSpectrum<ScalarFloat,N>) -> GenericSpectrum<ScalarFloat,N> {
                $result
            }
        }
    };
}

impl_generic_spectrum_lhs_float!(Mul, mul; self, other =>
    {GenericSpectrum(other.0.map(|e| self * e))}
);

impl_generic_spectrum_lhs_float!(Div, div; self, other =>
    {GenericSpectrum(other.0.map(|e| self / e))}
);

#[test]
fn spectrum_add_sub_mul_div() {
    use approx::abs_diff_eq;

    let a = GenericSpectrum::<ScalarFloat, 3>::from_slice(&[0.0, -0.3, 0.1]);
    let b = GenericSpectrum::<ScalarFloat, 3>::from_slice(&[
        ScalarFloat::from(0.1),
        ScalarFloat::from(0.2),
        ScalarFloat::from(0.4),
    ]);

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
        GenericSpectrum::<ScalarFloat, 3>::from_slice(&[
            ScalarFloat::from(0.0),
            ScalarFloat::from(-1.5),
            ScalarFloat::from(0.25)
        ])
    ));
    assert!(abs_diff_eq!(
        a * b,
        GenericSpectrum::<ScalarFloat, 3>::from_slice(&[
            ScalarFloat::from(0.0),
            ScalarFloat::from(-0.06),
            ScalarFloat::from(0.04)
        ])
    ));
}

#[test]
fn spectrum_assign_add_sub_mul_div() {
    use approx::abs_diff_eq;

    let mut a = GenericSpectrum::<ScalarFloat, 3>::from_slice(&[
        ScalarFloat::from(0.0),
        ScalarFloat::from(-0.3),
        ScalarFloat::from(0.1),
    ]);
    a += GenericSpectrum::<ScalarFloat, 3>::from_slice(&[0.1.into(), 0.2.into(), 0.4.into()]);

    assert!(abs_diff_eq!(
        a,
        GenericSpectrum::<ScalarFloat, 3>::from_slice(&[
            ScalarFloat::from(0.1),
            ScalarFloat::from(-0.1),
            ScalarFloat::from(0.5)
        ])
    ));

    let mut a = GenericSpectrum::<ScalarFloat, 3>::from_slice(&[
        ScalarFloat::from(0.0),
        ScalarFloat::from(-0.3),
        ScalarFloat::from(0.1),
    ]);
    a -= GenericSpectrum::<ScalarFloat, 3>::from_slice(&[0.1.into(), 0.2.into(), 0.4.into()]);

    assert!(abs_diff_eq!(
        a,
        GenericSpectrum::<ScalarFloat, 3>::from_slice(&[
            ScalarFloat::from(-0.1),
            ScalarFloat::from(-0.5),
            ScalarFloat::from(-0.3)
        ])
    ));

    let mut a = GenericSpectrum::<ScalarFloat, 3>::from_slice(&[
        ScalarFloat::from(0.0),
        ScalarFloat::from(-0.3),
        ScalarFloat::from(0.1),
    ]);
    a /= GenericSpectrum::<ScalarFloat, 3>::from_slice(&[0.1.into(), 0.2.into(), 0.4.into()]);

    assert!(abs_diff_eq!(
        a,
        GenericSpectrum::<ScalarFloat, 3>::from_slice(&[
            ScalarFloat::from(0.0),
            ScalarFloat::from(-1.5),
            ScalarFloat::from(0.25)
        ])
    ));

    let mut a = GenericSpectrum::<ScalarFloat, 3>::from_slice(&[
        ScalarFloat::from(0.0),
        ScalarFloat::from(-0.3),
        ScalarFloat::from(0.1),
    ]);
    a *= GenericSpectrum::<ScalarFloat, 3>::from_slice(&[
        ScalarFloat::from(0.1),
        ScalarFloat::from(0.2),
        ScalarFloat::from(0.4),
    ]);

    assert!(abs_diff_eq!(
        a,
        GenericSpectrum::<ScalarFloat, 3>::from_slice(&[
            ScalarFloat::from(0.0),
            ScalarFloat::from(-0.06),
            ScalarFloat::from(0.04)
        ])
    ));
}

#[test]
fn spectrum_lhs_mul_div() {
    use approx::abs_diff_eq;

    let mut a = GenericSpectrum::<ScalarFloat, 3>::from_slice(&[
        ScalarFloat::from(0.2),
        ScalarFloat::from(-0.4),
        ScalarFloat::from(0.1),
    ]);
    a = ScalarFloat::from(1.0) / a;

    assert!(abs_diff_eq!(
        a,
        GenericSpectrum::<ScalarFloat, 3>::from_slice(&[
            ScalarFloat::from(5.0),
            ScalarFloat::from(-2.5),
            ScalarFloat::from(10.0)
        ])
    ));

    let mut a = GenericSpectrum::<ScalarFloat, 3>::from_slice(&[
        ScalarFloat::from(0.2),
        ScalarFloat::from(-0.4),
        ScalarFloat::from(0.1),
    ]);
    a = 2.0 * a;

    assert!(abs_diff_eq!(
        a,
        GenericSpectrum::<3>::from_slice(&[0.4, -0.8, 0.2])
    ));
}

#[test]
fn spectrum_rhs_mul_div() {
    use approx::abs_diff_eq;

    let mut a = GenericSpectrum::<ScalarFloat, 3>::from_slice(&[0.2, -0.4, 0.1]);
    a = a / 2.0;

    assert!(abs_diff_eq!(
        a,
        GenericSpectrum::<3>::from_slice(&[0.1, -0.2, 0.05])
    ));

    let mut a = GenericSpectrum::<ScalarFloat, 3>::from_slice(&[0.2, -0.4, 0.1]);
    a = a * 2.0;

    assert!(abs_diff_eq!(
        a,
        GenericSpectrum::<ScalarFloat, 3>::from_slice(&[0.4, -0.8, 0.2])
    ));
}
