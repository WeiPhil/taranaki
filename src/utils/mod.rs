pub mod bitmap;
pub mod clparsing;
pub mod logger;
pub mod random;
pub mod scenes;
pub mod vector;
pub mod frame;
pub mod warp;

// Defining the Float,Int and Uint type that will later be made compilation dependent
pub type Float = f64;
#[allow(dead_code)]
pub type Int = i64;
pub type UInt = u64;

use std::f64;

pub const PI: Float = f64::consts::PI;
pub const INV_PI: Float = 1.0 / f64::consts::PI;
pub const INV_2PI: Float = 1.0 / (2.0 * f64::consts::PI);
pub const PI_2: Float = f64::consts::PI / 2.0;
pub const INF: Float = std::f64::INFINITY;
pub const NEG_INF: Float = std::f64::NEG_INFINITY;

#[allow(dead_code)]
pub const PI_4: Float = f64::consts::PI / 4.0;
