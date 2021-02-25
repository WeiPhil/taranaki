#[cfg(feature = "spectral")]
mod cie;
#[cfg(feature = "rgb")]
mod rgb;
#[cfg(feature = "spectral")]
pub mod smits;
#[cfg(feature = "spectral")]
mod wavelength;

use super::vector::Color3f;
use crate::base::Float;
use approx::{abs_diff_eq, AbsDiffEq};
use serde::{de, Deserialize, Deserializer, Serialize};

use na::{allocator::Allocator, *};
use std::ops::*;
// Re-exporting Zero trait for convenience
pub use num_traits::Zero;

// Rgb related
#[cfg(feature = "rgb")]
use self::rgb::RGBSpectrum;
#[cfg(feature = "rgb")]
pub type Spectrum = RGBSpectrum;
#[cfg(feature = "rgb")]
pub const SPECTRUM_SAMPLES: usize = 3;

// Spectral related
#[cfg(feature = "spectral")]
use self::wavelength::WavelengthSpectrum;
#[cfg(feature = "spectral")]
pub type Spectrum = WavelengthSpectrum;
#[cfg(feature = "spectral")]
pub use self::wavelength::Wavelengths;
#[cfg(feature = "spectral")]
pub const SPECTRUM_SAMPLES: usize = 1;

// #[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
pub enum SpectrumType {
    Reflectance,
    Illuminant,
    Wavelengths,
    Auto,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
#[serde(tag = "type")]
/// Configuration structure to parse both wavelength based spectrums
/// and rgb colors. Calling .into() on this type will automatically create
/// an adequate Spectrum type. In rgb mode spectrums are converted to rgb colors
/// while in spectral mode rgb values are uplifted using the Smits uplifting
pub enum SpectrumConfig {
    #[serde(rename = "reflectance")]
    Reflectance { rgb: Color3f },
    #[serde(rename = "illuminant")]
    Illuminant { rgb: Color3f },
    #[serde(rename = "wavelengths")]
    Wavelengths { values: Vec<(Float, Float)> },
}

impl From<SpectrumConfig> for Spectrum {
    fn from(config: SpectrumConfig) -> Spectrum {
        Spectrum::new(config)
    }
}

impl Spectrum {
    pub fn new(config: SpectrumConfig) -> Spectrum {
        #[cfg(feature = "spectral")]
        {
            match config {
                SpectrumConfig::Reflectance { rgb } => {
                    Spectrum::from_rgb(&rgb, SpectrumType::Reflectance)
                }
                SpectrumConfig::Illuminant { rgb } => {
                    Spectrum::from_rgb(&rgb, SpectrumType::Illuminant)
                }
                SpectrumConfig::Wavelengths { values } => Spectrum::from_wavelengths(values),
            }
        }
        #[cfg(feature = "rgb")]
        {
            match config {
                SpectrumConfig::Reflectance { rgb } => Spectrum::from_rgb(&rgb),
                SpectrumConfig::Illuminant { rgb } => Spectrum::from_rgb(&rgb),
                SpectrumConfig::Wavelengths { values } => Spectrum::from_wavelengths(values),
            }
        }
    }
}

/// Helper to deserialize a SpectrumConfig as a reflectance rgb color or a wavelength-based spectrum
// pub fn from_reflectance_spectrum<'de, D: Deserializer<'de>>(
//     deserializer: D,
// ) -> std::result::Result<SpectrumConfig, D::Error> {
//     match toml::Value::deserialize(deserializer)? {
//         toml::Value::Array(vec) => {
//             if let (Ok(val0), Ok(val1), Ok(val2)) = (
//                 vec[0].clone().try_into::<Float>(),
//                 vec[1].clone().try_into::<Float>(),
//                 vec[2].clone().try_into::<Float>(),
//             ) {
//                 return Ok(RgbSpectrumConfig::Auto {
//                     value: Color3f::new(val0, val1, val2),
//                 });
//             } else {
//                 return Err(de::Error::custom(
//                     "Expected an array of three float or an RgbSpectrumConfig})",
//                 ));
//             }
//         }
//         _ => Err(de::Error::custom("expected an rgb color")),
//     }
// }

/// Trait representing a conversion to a CIE XYZ color
pub trait ToXyz {
    #[cfg(not(feature = "spectral"))]
    fn to_xyz(self) -> Color3f;
    #[cfg(feature = "spectral")]
    fn to_xyz(self, spectrum: &WavelengthSpectrum) -> Color3f;
}

/// Trait representing a conversion to a linear rgb color
pub trait ToRgb {
    #[cfg(not(feature = "spectral"))]
    fn to_rgb(self) -> Color3f;
    #[cfg(feature = "spectral")]
    fn to_rgb(self, wavelengths: &Wavelengths) -> Color3f;
}

/// Trait representing a conversion to a linear rgb color
pub trait ToLuminance {
    #[cfg(not(feature = "spectral"))]
    fn to_luminance(self) -> Float;
    #[cfg(feature = "spectral")]
    fn to_luminance(self, wavelengths: &Wavelengths) -> Float;
}

/// Trait representing the ability to create an instance from a vector of
/// wavelenght/value pairs.
pub trait FromWavelengths {
    fn from_wavelengths(wavelength_values: Vec<(Float, Float)>) -> Self;
}

/// Trait representing the ability to create an instance from a linear rgb color
pub trait FromRGB {
    #[cfg(not(feature = "spectral"))]
    fn from_rgb(rgb: &Color3f) -> Self;
    #[cfg(feature = "spectral")]
    fn from_rgb(rgb: &Color3f, spectrum_type: SpectrumType) -> Self;
}

/// Trait representing the ability to create an instance from a CIE XYZ color
pub trait FromXYZ {
    #[cfg(not(feature = "spectral"))]
    fn from_xyz(rgb: &Color3f) -> Self;
    #[cfg(feature = "spectral")]
    fn from_xyz(rgb: &Color3f, spectrum_type: SpectrumType) -> Self;
}

#[derive(Debug, Clone, PartialEq)]
pub struct GenericSpectrum<N>(VectorN<Float, N>)
where
    N: DimName,
    DefaultAllocator: Allocator<Float, N>;

impl<N> GenericSpectrum<N>
where
    N: DimName,
    DefaultAllocator: Allocator<Float, N>,
{
    #[inline]
    pub fn from_slice(data: &[Float]) -> GenericSpectrum<N> {
        GenericSpectrum(VectorN::from_fn(|i, _| data[i]))
    }

    #[inline]
    pub fn repeat(value: Float) -> GenericSpectrum<N> {
        GenericSpectrum(VectorN::repeat(value))
    }

    #[inline]
    pub fn sqrt(&self) -> GenericSpectrum<N> {
        GenericSpectrum(self.0.map(Float::sqrt))
    }

    #[inline]
    pub fn min(&self) -> Float {
        self.0.min()
    }

    #[inline]
    pub fn max(&self) -> Float {
        self.0.max()
    }

    #[inline]
    pub fn clamp(&self, min: Float, max: Float) -> GenericSpectrum<N> {
        GenericSpectrum(self.0.map(|value| Float::clamp(value, min, max)))
    }

    #[inline]
    pub fn is_finite(&self) -> bool {
        self.0
            .fold(true, |res, value| res && Float::is_finite(value))
    }

    #[inline]
    pub fn is_nan(&self) -> bool {
        self.0.fold(true, |res, value| res && Float::is_nan(value))
    }

    #[inline]
    pub fn is_infinite(&self) -> bool {
        self.0
            .fold(true, |res, value| res && Float::is_infinite(value))
    }

    #[inline]
    pub fn data(&self) -> &<DefaultAllocator as Allocator<Float, N, U1>>::Buffer {
        &self.0.data
    }
}

macro_rules! generic_spectrum_copy_variants {
    ( $($num:ty),* ) => {
        $(
            impl Copy for GenericSpectrum<$num> where DefaultAllocator: Allocator<Float, $num> {}
        )*
    };
}

generic_spectrum_copy_variants!(
    U1, U2, U3, U4, U5, U6, U7, U8, U9, U10, U11, U12, U13, U14, U15, U16, U17, U18, U19, U20, U21,
    U22, U23, U24, U25, U26, U27, U28, U29, U30, U31, U32, U33, U34, U35, U36, U37, U38, U39, U40,
    U41, U42, U43, U44, U45, U46, U47, U48, U49, U50, U51, U52, U53, U54, U55, U56, U57, U58, U59,
    U60, U61, U62, U63, U64, U65, U66, U67, U68, U69, U70, U71, U72, U73, U74, U75, U76, U77, U78,
    U79, U80, U81, U82, U83, U84, U85, U86, U87, U88, U89, U90, U91, U92, U93, U94, U95, U96, U97,
    U98, U99, U100, U101, U102, U103, U104, U105, U106, U107, U108, U109, U110, U111, U112, U113,
    U114, U115, U116, U117, U118, U119, U120, U121, U122, U123, U124, U125, U126, U127
);

impl<N> AbsDiffEq for GenericSpectrum<N>
where
    N: DimName,
    DefaultAllocator: Allocator<Float, N>,
{
    type Epsilon = Float;

    fn default_epsilon() -> Float {
        VectorN::default_epsilon()
    }

    fn abs_diff_eq(&self, rhs: &GenericSpectrum<N>, epsilon: Self::Epsilon) -> bool {
        abs_diff_eq!(&self.0, &rhs.0, epsilon = epsilon)
    }
}

impl<N> Zero for GenericSpectrum<N>
where
    N: DimName,
    DefaultAllocator: Allocator<Float, N>,
{
    #[inline]
    fn zero() -> Self {
        GenericSpectrum(VectorN::zero())
    }

    #[inline]
    fn is_zero(&self) -> bool {
        self.0.is_zero()
    }
}

impl<N> From<VectorN<Float, N>> for GenericSpectrum<N>
where
    N: DimName,
    DefaultAllocator: Allocator<Float, N>,
{
    fn from(vec: VectorN<Float, N>) -> Self {
        GenericSpectrum(vec)
    }
}

impl<N> Index<usize> for GenericSpectrum<N>
where
    N: DimName,
    DefaultAllocator: Allocator<Float, N>,
{
    type Output = Float;

    #[inline]
    fn index(&self, index: usize) -> &Self::Output {
        &self.0[index]
    }
}

impl<N> IndexMut<usize> for GenericSpectrum<N>
where
    N: DimName,
    DefaultAllocator: Allocator<Float, N>,
{
    #[inline]
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.0[index]
    }
}

macro_rules! impl_generic_spectrum_variant {
    ($operatortrait:ident,$operatorfunc:ident,$othertype:ty; $self:ident,$other:ident => $resultref:block , $result:block) => {
        impl<N> $operatortrait<&$othertype> for GenericSpectrum<N>
        where
            N: DimName,
            DefaultAllocator: Allocator<Float, N>,
        {
            type Output = GenericSpectrum<N>;

            fn $operatorfunc($self, $other: &$othertype) -> Self {
                $resultref
            }
        }

        impl<N> $operatortrait<$othertype> for GenericSpectrum<N>
        where
            N: DimName,
            DefaultAllocator: Allocator<Float, N>,
        {
            type Output = GenericSpectrum<N>;

            fn $operatorfunc($self, $other: $othertype) -> Self {
                $result
            }
        }

        impl<N> $operatortrait<$othertype> for &GenericSpectrum<N>
        where
            N: DimName,
            DefaultAllocator: Allocator<Float, N>,
        {
            type Output = GenericSpectrum<N>;

            fn $operatorfunc($self, $other: $othertype) -> GenericSpectrum<N> {
                $result
            }
        }

        impl<N> $operatortrait<&$othertype> for &GenericSpectrum<N>
        where
            N: DimName,
            DefaultAllocator: Allocator<Float, N>,
        {
            type Output = GenericSpectrum<N>;

            fn $operatorfunc($self, $other: &$othertype) -> GenericSpectrum<N> {
                $resultref
            }
        }
    };
}

macro_rules! impl_generic_spectrum_variant_assign {
    ($operatortrait:ident,$operatorfunc:ident,$othertype:ty; $self:ident,$other:ident => $resultref:block , $result:block) => {
        impl<N> $operatortrait<&$othertype> for GenericSpectrum<N>
        where
            N: DimName,
            DefaultAllocator: Allocator<Float, N>,
        {
            fn $operatorfunc(&mut $self, $other: &$othertype) {
                $resultref
            }
        }

        impl<N> $operatortrait<$othertype> for GenericSpectrum<N>
        where
            N: DimName,
            DefaultAllocator: Allocator<Float, N>,
        {
            fn $operatorfunc(&mut $self, $other: $othertype) {
                $result
            }
        }
    };
}

/******* Generic Spectrum operations *******/

impl_generic_spectrum_variant!(Add, add, GenericSpectrum<N>; self, other =>
    {GenericSpectrum(&self.0 + &other.0)},
    {GenericSpectrum(&self.0 + other.0)}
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
    {GenericSpectrum(&self.0 - &other.0)},
    {GenericSpectrum(&self.0 - other.0)}
);

impl_generic_spectrum_variant_assign!(SubAssign, sub_assign, GenericSpectrum<N>;self, other =>
    {self.0 -= &other.0},
    {self.0 -= other.0}
);

/******* Float related operations *******/

impl_generic_spectrum_variant!(Mul, mul, Float; self, other =>
    {GenericSpectrum(&self.0 * *other)},
    {GenericSpectrum(&self.0 * other)}
);

impl_generic_spectrum_variant!(Div, div, Float; self, other =>
    {GenericSpectrum(&self.0 / *other)},
    {GenericSpectrum(&self.0 / other)}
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
    ($operatortrait:ident,$operatorfunc:ident; $self:ident,$other:ident => $resultref:block , $result:block) => {
        impl<N> $operatortrait<&GenericSpectrum<N>> for Float
        where
            N: DimName,
            DefaultAllocator: Allocator<Float, N>,
        {
            type Output = GenericSpectrum<N>;

            fn $operatorfunc($self, $other: &GenericSpectrum<N>) -> GenericSpectrum<N> {
                $resultref
            }
        }

        impl<N> $operatortrait<GenericSpectrum<N>> for Float
        where
            N: DimName,
            DefaultAllocator: Allocator<Float, N>,
        {
            type Output = GenericSpectrum<N>;

            fn $operatorfunc($self, $other: GenericSpectrum<N>) -> GenericSpectrum<N> {
                $resultref
            }
        }
    };
}

impl_generic_spectrum_lhs_float!(Mul, mul; self, other =>
    {other * self},
    {other * self}
);

impl_generic_spectrum_lhs_float!(Div, div; self, other =>
    {other / self},
    {other / self}
);

#[test]
fn spectrum_add_sub_mul_div() {
    use approx::abs_diff_eq;

    let a = Spectrum::from_slice(&[0.0, -0.3, 0.1]);
    let b = Spectrum::from_slice(&[0.1, 0.2, 0.4]);

    assert!(abs_diff_eq!(a + b, Spectrum::from_slice(&[0.1, -0.1, 0.5])));
    assert!(abs_diff_eq!(
        a - b,
        Spectrum::from_slice(&[-0.1, -0.5, -0.3])
    ));
    assert!(abs_diff_eq!(
        a / b,
        Spectrum::from_slice(&[0.0, -1.5, 0.25])
    ));
    assert!(abs_diff_eq!(
        a * b,
        Spectrum::from_slice(&[0.0, -0.06, 0.04])
    ));
}

#[test]
fn spectrum_assign_add_sub_mul_div() {
    use approx::abs_diff_eq;

    let mut a = Spectrum::from_slice(&[0.0, -0.3, 0.1]);
    a += Spectrum::from_slice(&[0.1, 0.2, 0.4]);

    assert!(abs_diff_eq!(a, Spectrum::from_slice(&[0.1, -0.1, 0.5])));

    let mut a = Spectrum::from_slice(&[0.0, -0.3, 0.1]);
    a -= Spectrum::from_slice(&[0.1, 0.2, 0.4]);

    assert!(abs_diff_eq!(a, Spectrum::from_slice(&[-0.1, -0.5, -0.3])));

    let mut a = Spectrum::from_slice(&[0.0, -0.3, 0.1]);
    a /= Spectrum::from_slice(&[0.1, 0.2, 0.4]);

    assert!(abs_diff_eq!(a, Spectrum::from_slice(&[0.0, -1.5, 0.25])));

    let mut a = Spectrum::from_slice(&[0.0, -0.3, 0.1]);
    a *= Spectrum::from_slice(&[0.1, 0.2, 0.4]);

    assert!(abs_diff_eq!(a, Spectrum::from_slice(&[0.0, -0.06, 0.04])));
}
