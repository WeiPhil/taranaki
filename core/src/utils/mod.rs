pub mod bitmap;
pub mod common;
pub mod frame;
pub mod logger;
pub mod random;
pub mod vector;
pub mod warp;

// Defining the Float,Int and Uint type that will later be made compilation dependent
pub type Float = f32;
#[allow(dead_code)]
pub type Int = i32;
pub type UInt = u32;

use std::f32;
use std::f32::consts;
// use std::f64;
// use std::f64::consts;

pub const PI: Float = consts::PI;
pub const INV_PI: Float = consts::FRAC_1_PI;
pub const INV_2PI: Float = 1.0 as Float / (2.0 as Float * PI);
pub const PI_2: Float = consts::FRAC_PI_2;
pub const INF: Float = Float::INFINITY;
pub const NEG_INF: Float = Float::NEG_INFINITY;

#[allow(dead_code)]
pub const PI_4: Float = consts::FRAC_PI_4;
