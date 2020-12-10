use super::{Float, Int, UInt};
use na::{
    Affine3, Matrix4, Perspective3, Point2, Point3, Projective3, Rotation3, SimilarityMatrix3,
    Translation3, Vector2, Vector3, Vector4,
};

/// Typedefs of the different n-dimensional vectors used
pub type Vector4f = Vector4<Float>;
pub type Color4f = Vector4f;
pub type Vector3f = Vector3<Float>;
pub type Normal3f = Vector3f;
pub type Color3f = Vector3f;
pub type Vector3i = Vector3<Int>;
pub type Vector3u = Vector3<UInt>;
pub type Vector2f = Vector2<Float>;
pub type Vector2u = Vector2<UInt>;
pub type Vector2i = Vector2<Int>;

/**
 *  Typefs of the different n-dimensional points used.
 *  Note that points are different than vectors. For example,
 *  when used together with transformations they're homogenous
 *  coordinate is 1 whereas vectors have it set to 0.
 *  A consequence of that is that subtracting a point B to a point A
 *  will result in a vector AB but addition, multiplication and divisions
 *  are meaningless and not allowed. If this is required the underlying vector
 *  can always be retrieved using `point.coords`
 */
pub type Point3f = Point3<Float>;
pub type Point3u = Point3<UInt>;
pub type Point3i = Point3<Int>;
pub type Point2f = Point2<Float>;
pub type Point2u = Point2<UInt>;
pub type Point2i = Point2<Int>;

/// Forced 32bit float types
pub type Vector3f32 = Vector3<f32>;
pub type Point3f32 = Vector3<f32>;
pub type Normal3f32 = Vector3<f32>;
pub type Point2f32 = Vector2<f32>;

/// Homogeneous coordinate matrices and projective transformations
pub type Matrix4f = Matrix4<Float>;
pub type Transform3f = Projective3<Float>;
pub type Affine3f = Affine3<Float>;
pub type SimilarityMatrix3f = SimilarityMatrix3<Float>;
pub type Translation3f = Translation3<Float>;
pub type Rotation3f = Rotation3<Float>;
pub type Perspective3f = Perspective3<Float>;
