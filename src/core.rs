extern crate num;
extern crate rand;

pub mod bsdfs;
pub mod camera;
pub mod geometry;
pub mod hittable;
pub mod random;
pub mod ray;
pub mod vector;
pub mod warp;

use num::Float as math;

// Defining the Float,Int and Uint type that will later be made compilation dependent
pub type Float = f64;
pub type Int = i64;
pub type UInt = u64;

use std::f64;
pub const PI: Float = f64::consts::PI;
pub const PI_2: Float = f64::consts::PI / 2.0;
pub const PI_4: Float = f64::consts::PI / 4.0;
