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

// Defining the Float,Int and Uint type that will later be made compilation dependent
#[cfg(not(feature = "double_precision"))]
pub type Float = f32;
#[cfg(feature = "double_precision")]
pub type Float = f64;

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

pub const PI: Float = consts::PI;
pub const PI_2: Float = consts::FRAC_PI_2;
pub const PI_4: Float = consts::FRAC_PI_4;
pub const INV_PI: Float = consts::FRAC_1_PI;
pub const INV_2PI: Float = 1.0 / (2.0 * PI);
pub const INV_4PI: Float = 1.0 / (4.0 * PI);
pub const INV_SQRT_PI: Float = 0.5 * consts::FRAC_2_SQRT_PI;
pub const SQRT_2: Float = consts::SQRT_2;

pub const INF: Float = Float::INFINITY;
pub const NEG_INF: Float = Float::NEG_INFINITY;

/// Epsilon value adjustment for floating point issues
#[cfg(not(feature = "double_precision"))]
pub const EPSILON: Float = 1e-8;
#[cfg(feature = "double_precision")]
pub const EPSILON: Float = 1e-12;
