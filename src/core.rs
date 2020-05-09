extern crate num;

pub mod array;

use array::Array;
use generic_array::typenum::{U2, U3, U4};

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
