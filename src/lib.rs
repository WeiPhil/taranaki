extern crate nalgebra as na;
extern crate num;
extern crate rand;

pub mod core;

// Defining the Float,Int and Uint type that will later be made compilation dependent
pub type Float = f64;
pub type Int = i64;
pub type UInt = u64;

use std::f64;

pub const PI: Float = f64::consts::PI;
pub const PI_2: Float = f64::consts::PI / 2.0;
pub const PI_4: Float = f64::consts::PI / 4.0;
