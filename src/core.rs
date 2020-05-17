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
use num::Float as math;

// Defining the Float,Int and Uint type that will later be made compilation dependent
pub type Float = f64;
pub type Int = i64;
pub type UInt = u64;

use std::f64;
pub const PI: Float = f64::consts::PI;
pub const PI_2: Float = f64::consts::PI / 2.0;
pub const PI_4: Float = f64::consts::PI / 4.0;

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

// Some specific utility functions (could be abstracted at some point if too many)

/// Reflects a ray in world space (further simplifcation possible once in local space)
pub fn reflect(w: &Vector3f, n: &Vector3f) -> Vector3f {
    w - (2.0 * w.dot(&n) * n)
}

/// Refracts a ray in world space (/!\ assumes `w` and `n` as unit vectors
/// eta is also assumed to be defined as incident_eta / transmitted_eta
pub fn refract(w: &Vector3f, n: &Vector3f, eta: Float) -> Vector3f {
    let cos_theta = (-w).dot(n);
    let r_parallel = eta * (w + cos_theta * n);
    let r_perp = -math::sqrt(1.0 - r_parallel.norm_squared()) * n;
    r_parallel + r_perp
}
