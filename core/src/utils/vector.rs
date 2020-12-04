use super::{Float, Int, UInt};
use na::{
    Affine3, Dynamic, Matrix, Matrix4, Perspective3, Point3, Projective3, Rotation3,
    SimilarityMatrix3, Translation3, VecStorage, Vector2, Vector3, Vector4, U2, U3,
};

/// Convenience module to regroup all used Matrix and Vector formulations
pub type Vector3f = Vector3<Float>;
pub type Point3f = Vector3f;
pub type Normal3f = Vector3f;
pub type Color3f = Vector3f;
pub type Color4f = Vector4<Float>;
pub type Vector2f = Vector2<Float>;

pub type Point3F = Point3<Float>;

pub type Vector2u = Vector2<UInt>;
pub type Vector2i = Vector2<Int>;
pub type Vector3i = Vector3<Int>;
pub type Vector3u = Vector3<UInt>;
pub type Point2f = Vector2f;
pub type Point2u = Vector2u;
pub type Point2i = Vector2i;
pub type Point3i = Vector3i;

/// Forced 32bit float types
pub type Vector3f32 = Vector3<f32>;
pub type Point3f32 = Vector3<f32>;
pub type Normal3f32 = Vector3<f32>;
pub type Point2f32 = Vector2<f32>;

/// D x 3 matrices
pub type MatrixD3f = Matrix<Float, Dynamic, U3, VecStorage<Float, Dynamic, U3>>;
pub type MatrixD2f = Matrix<Float, Dynamic, U2, VecStorage<Float, Dynamic, U2>>;

/// Homogeneous coordinate matrices for transformations
pub type Matrix4f = Matrix4<Float>;
pub type Affine3f = Affine3<Float>;
pub type Transform3f = Projective3<Float>;
pub type SimilarityMatrix3f = SimilarityMatrix3<Float>;
pub type Translation3f = Translation3<Float>;
pub type Rotation3f = Rotation3<Float>;
pub type Perspective3f = Perspective3<Float>;
