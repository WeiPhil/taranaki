use super::{Float, Int, ScalarFloat, UInt};
use na::{Complex, Matrix2, Point2, Point3, Point4, Vector2, Vector3, Vector4};

// Re-exporting Zero trait for convenience
pub use num_traits::Zero;

/// Typedefs of the different n-dimensional vectors used
pub type Vector4f = Vector4<Float>;
pub type Vector4fs = Vector4<ScalarFloat>;
pub type Color4f = Vector4f;
pub type Vector3f = Vector3<Float>;
pub type Vector3fs = Vector3<ScalarFloat>;
pub type Normal3f = Vector3f;
pub type Normal3fs = Vector3fs;
pub type Color3f = Vector3f;
pub type Color3fs = Vector3fs;
pub type Vector3i = Vector3<Int>;
pub type Vector3u = Vector3<UInt>;
pub type Vector2f = Vector2<Float>;
pub type Vector2fs = Vector2<ScalarFloat>;
pub type Vector2u = Vector2<UInt>;
pub type Vector2i = Vector2<Int>;
pub type Vector2s = Vector2<usize>;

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
pub type Point4f = Point4<Float>;
pub type Point4fs = Point4<ScalarFloat>;
pub type Point3f = Point3<Float>;
pub type Point3fs = Point3<ScalarFloat>;
pub type Point3u = Point3<UInt>;
pub type Point3i = Point3<Int>;
pub type Point2f = Point2<Float>;
pub type Point2fs = Point2<ScalarFloat>;
pub type Point2u = Point2<UInt>;
pub type Point2i = Point2<Int>;

/// Forced 32bit float types
pub type Vector2f32 = Vector2<f32>;
pub type Vector3f32 = Vector3<f32>;
pub type Point3f32 = Point3<f32>;
pub type Normal3f32 = Vector3<f32>;
pub type Point2f32 = Point2<f32>;

/// Complex Types
pub type ComplexMatrix2f = Matrix2<Complex<Float>>;
