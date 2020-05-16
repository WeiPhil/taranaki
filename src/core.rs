extern crate num;
extern crate rand;

pub mod array;
pub mod bsdfs;
pub mod camera;
pub mod geometry;
pub mod hittable;
pub mod random;
pub mod ray;
pub mod warp;

use array::Array;

use generic_array::typenum::{U2, U3, U4};

// Defining the Float,Int and Uint type that will later be made compilation dependent
pub type Float = f64;
pub type Int = i64;
pub type UInt = u64;

use std::f64;
const PI: Float = f64::consts::PI;
const PI_2: Float = f64::consts::PI / 2.0;

/// Vectors

pub type Vector2f = Array<Float, U2>;
pub type Vector3f = Array<Float, U3>;
pub type Vector4f = Array<Float, U4>;

pub type Vector2i = Array<Int, U2>;
pub type Vector3i = Array<Int, U3>;

pub type Vector2u = Array<UInt, U2>;
pub type Vector3u = Array<UInt, U3>;

pub type Point2i = Array<Int, U3>;
pub type Point3i = Array<Int, U3>;

pub type Point2f = Array<Float, U2>;
pub type Point3f = Array<Float, U3>;

pub type Normal3f = Array<Float, U3>;

pub type Color3f = Array<Float, U3>;
pub type Color4f = Array<Float, U4>;

/// Matrices

pub type Matrix2f = Array<Array<Float, U2>, U2>;
pub type Matrix3f = Array<Array<Float, U3>, U3>;

// Some specific utility functions

pub fn reflect(v: &Vector3f, n: &Vector3f) -> Vector3f {
    v - (2.0 * v.dot(&n) * n)
}
