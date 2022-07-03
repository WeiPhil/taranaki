pub mod bitmap;
pub mod frame;
pub mod logger;
pub mod optics;
#[macro_use]
pub mod configparsing;
pub mod bbox;
pub mod color;
pub mod debug;
pub mod filemanager;
pub mod math;
pub mod microfacet;
pub mod mipmap;
pub mod pathsampling;
pub mod pmf;
pub mod random;
pub mod ray;
pub mod records;
pub mod spectrum;
pub mod transform;
pub mod vector;
pub mod warp;

use na::Complex;
pub use num_traits::Float as FloatTrait;

#[cfg(feature = "backward_autodiff")]
use na::autodiff::backward::Diff;
#[cfg(feature = "forward_autodiff")]
use na::autodiff::forward::Dual;

// Defining the ScalarFloat,Int and Uint type that will later be made compilation dependent
#[cfg(not(feature = "double_precision"))]
pub type ScalarFloat = f32;
#[cfg(feature = "double_precision")]
pub type ScalarFloat = f64;

#[cfg(feature = "forward_autodiff")]
pub type Float = Dual<ScalarFloat, 1>;
#[cfg(feature = "backward_autodiff")]
pub type Float = Diff<ScalarFloat>;
#[cfg(not(any(feature = "forward_autodiff", feature = "backward_autodiff")))]
pub type Float = ScalarFloat;

pub type ComplexFloat = Complex<Float>;

#[cfg(not(feature = "double_precision"))]
use std::f32;
#[cfg(not(feature = "double_precision"))]
use std::f32::consts;
#[cfg(feature = "double_precision")]
use std::f64;
#[cfg(feature = "double_precision")]
use std::f64::consts;

pub type Int = i32;
pub type UInt = u32;

pub type UInt32 = u32;
pub type Int32 = i32;

pub type UInt64 = u64;
pub type Int64 = i64;

pub const PI: ScalarFloat = consts::PI;
pub const PI_2: ScalarFloat = consts::FRAC_PI_2;
pub const PI_4: ScalarFloat = consts::FRAC_PI_4;
pub const INV_PI: ScalarFloat = consts::FRAC_1_PI;
pub const INV_2PI: ScalarFloat = 1.0 / (2.0 * PI);
pub const INV_4PI: ScalarFloat = 1.0 / (4.0 * PI);
pub const INV_SQRT_PI: ScalarFloat = 0.5 * consts::FRAC_2_SQRT_PI;
pub const SQRT_2: ScalarFloat = consts::SQRT_2;

/// Epsilon value adjustment for floating point issues
#[cfg(not(feature = "double_precision"))]
pub const EPSILON: ScalarFloat = 1e-8;
#[cfg(feature = "double_precision")]
pub const EPSILON: ScalarFloat = 1e-12;
