use super::{Float, UInt};
use na::{Vector2, Vector3, Vector4};

/// Convenience module to regroup all used Matrix and Vector formulations
pub type Vector3f = Vector3<Float>;
pub type Point3f = Vector3<Float>;
pub type Normal3f = Vector3<Float>;
pub type Color3f = Vector3<Float>;
pub type Color4f = Vector4<Float>;
pub type Vector2f = Vector2<Float>;

pub type Point2f = Vector2<Float>;
pub type Point2u = Vector2<UInt>;
pub type Vector2u = Vector2<UInt>;
