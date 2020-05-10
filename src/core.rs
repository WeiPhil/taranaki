extern crate num;

pub mod array;
pub mod matrix;

use array::Array;
use generic_array::typenum::{U2, U3, U4};

/// Vectors

pub type Vector2f = Array<f32, U2>;
pub type Vector3f = Array<f32, U3>;
pub type Vector4f = Array<f32, U4>;

pub type Vector2d = Array<f64, U2>;
pub type Vector3d = Array<f64, U3>;
pub type Vector4d = Array<f64, U4>;

pub type Vector3i = Array<i32, U3>;

pub type Point3i = Array<i32, U3>;
pub type Point3f = Array<f32, U3>;

pub type Normal3f = Array<f32, U3>;

pub type Color3f = Array<f32, U3>;

/// Matrices

pub type Matrix3f = Array<Array<f32, U3>, U3>;
pub type Matrix3d = Array<Array<f64, U2>, U2>;

pub type Matrix2f = Array<Array<f32, U2>, U2>;
pub type Matrix2d = Array<Array<f64, U2>, U2>;

// Convenience function wrapper
// #[allow(non_snake_case)]
// pub fn Vector3f(x: f32, y: f32, z: f32) -> Vector3f {
//     Vector3f::from([x, y, z])
// }
// #[allow(non_snake_case)]
// pub fn Point3f(x: f32, y: f32, z: f32) -> Vector3f {
//     Vector3f::from([x, y, z])
// }
// #[allow(non_snake_case)]
// pub fn Normal3f(x: f32, y: f32, z: f32) -> Vector3f {
//     Vector3f::from([x, y, z])
// }
// #[allow(non_snake_case)]
// pub fn Color3f(r: f32, g: f32, b: f32) -> Vector3f {
//     Vector3f::from([r, g, b])
// }
