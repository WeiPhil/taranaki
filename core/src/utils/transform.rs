use std::{
    fmt::Display,
    ops::{Mul, MulAssign},
};

use super::Float;
use crate::{
    gen_enum_config, gen_struct_config, ray::Ray, utils::parsing::from_rows, utils::vector::*,
};
use na::{
    Affine3, Matrix3, Matrix4, Perspective3, Projective3, Rotation3, SimilarityMatrix3,
    Translation3, Unit,
};

/// Homogeneous coordinate matrices and projective transformations
pub type Matrix4f = Matrix4<Float>;
pub type Matrix3f = Matrix3<Float>;
pub type Transform3f = Projective3<Float>;
pub type Affine3f = Affine3<Float>;
pub type SimilarityMatrix3f = SimilarityMatrix3<Float>;
pub type Translation3f = Translation3<Float>;
pub type Rotation3f = Rotation3<Float>;
pub type Perspective3f = Perspective3<Float>;

#[derive(Debug, Clone, Copy)]
pub struct Transform {
    matrix: Matrix4f,
    inv_matrix: Matrix4f,
}

impl Display for Transform {
    fn fmt(&self, fmt: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(fmt, "{}", self.matrix)
    }
}

impl Transform {
    pub fn new(config: TransformConfig) -> Transform {
        let mut transform = Transform::identity();

        // We apply transformations in the reverse order such that the listed transforms are applied in logical order
        for transform_config in config.0.into_iter().rev() {
            let next_transform: Transform = match transform_config {
                TransformVariantConfig::RawMatrix(config) => Transform::raw(config.matrix),
                TransformVariantConfig::Scaling(config) => Transform::scale(config.scale),
                TransformVariantConfig::Translation(config) => {
                    Transform::translation(config.translate)
                }
                TransformVariantConfig::Rotation(config) => {
                    Transform::axis_rotation(Unit::new_normalize(config.axis), config.angle)
                }
                TransformVariantConfig::Lookat(config) => {
                    Transform::lookat(config.origin, config.target, config.up)
                }
            };
            transform *= next_transform;
        }

        transform
    }

    pub fn matrix(&self) -> &Matrix4f {
        &self.matrix
    }

    /// Returns the inverse Transform
    pub fn inverse(&self) -> Transform {
        Transform {
            matrix: self.inv_matrix,
            inv_matrix: self.matrix,
        }
    }

    /// Returns the transpose Transform
    pub fn transpose(&self) -> Transform {
        Transform {
            matrix: self.matrix.transpose(),
            inv_matrix: self.inv_matrix.transpose(),
        }
    }

    pub fn identity() -> Transform {
        Transform {
            matrix: Matrix4f::identity(),
            inv_matrix: Matrix4f::identity(),
        }
    }

    pub fn raw(matrix: Matrix4f) -> Transform {
        let transform = Transform3f::from_matrix_unchecked(matrix);
        Transform {
            matrix,
            inv_matrix: transform.inverse().into_inner(),
        }
    }

    pub fn translation(translation: Vector3f) -> Transform {
        Transform {
            matrix: Matrix4f::from_rows(&[
                [1.0, 0.0, 0.0, translation.x].into(),
                [0.0, 1.0, 0.0, translation.y].into(),
                [0.0, 0.0, 1.0, translation.z].into(),
                [0.0, 0.0, 0.0, 1.0].into(),
            ]),
            inv_matrix: Matrix4f::from_rows(&[
                [1.0, 0.0, 0.0, -translation.x].into(),
                [0.0, 1.0, 0.0, -translation.y].into(),
                [0.0, 0.0, 1.0, -translation.z].into(),
                [0.0, 0.0, 0.0, 1.0].into(),
            ]),
        }
    }

    pub fn scale(scale: Vector3f) -> Transform {
        Transform {
            matrix: Matrix4f::from_rows(&[
                [scale.x, 0.0, 0.0, 0.0].into(),
                [0.0, scale.y, 0.0, 0.0].into(),
                [0.0, 0.0, scale.z, 0.0].into(),
                [0.0, 0.0, 0.0, 1.0].into(),
            ]),
            inv_matrix: Matrix4f::from_rows(&[
                [1.0 / scale.x, 0.0, 0.0, 0.0].into(),
                [0.0, 1.0 / scale.y, 0.0, 0.0].into(),
                [0.0, 0.0, 1.0 / scale.z, 0.0].into(),
                [0.0, 0.0, 0.0, 1.0].into(),
            ]),
        }
    }

    #[inline(always)]
    pub fn uniform_scale(scale: Float) -> Transform {
        Transform::scale(Vector3f::new(scale, scale, scale))
    }

    pub fn axis_rotation(axis: Unit<Vector3f>, angle: Float) -> Transform {
        let transform = Transform3f::from_matrix_unchecked(
            Rotation3f::from_axis_angle(&axis, angle.to_radians()).to_homogeneous(),
        );
        Transform {
            matrix: transform.into_inner(),
            inv_matrix: transform.inverse().into_inner(),
        }
    }

    pub fn perspective(aspect: f32, fovy: f32, znear: f32, zfar: f32) -> Transform {
        let tan_half_fov = 1.0 / (fovy * 0.5).tan();

        let mut m = Matrix4f::zeros();

        m[(0, 0)] = tan_half_fov;
        m[(1, 1)] = aspect * tan_half_fov;
        m[(2, 2)] = -(zfar + znear) / (zfar - znear);
        m[(2, 3)] = -(2.0 * zfar * znear) / (zfar - znear);
        m[(3, 2)] = 1.0;

        println!("perspective : {}", m);

        let transform = Transform3f::from_matrix_unchecked(m);

        println!("perspective {:?}", transform);

        Transform {
            matrix: transform.into_inner(),
            inv_matrix: transform.inverse().into_inner(),
        }
    }

    pub fn lookat(origin: Point3f, target: Point3f, up: Vector3f) -> Transform {
        // Camera direction looking at z
        let z_axis: Vector3f = (target - origin).normalize();
        let x_axis: Vector3f = up.normalize().cross(&z_axis).normalize();
        let y_axis: Vector3f = z_axis.cross(&x_axis);

        #[rustfmt::skip]
        let lookat: Matrix4f = Matrix4f::new(x_axis.x,y_axis.x,z_axis.x,origin.x,
                                            x_axis.y,y_axis.y,z_axis.y,origin.y,
                                            x_axis.z,y_axis.z,z_axis.z,origin.z,
                                            0.0     ,0.0     ,0.0     ,1.0);

        let transform = Transform3f::from_matrix_unchecked(lookat);

        println!("lookat {}", lookat);
        println!("lookat_transform {:?}", transform);

        Transform {
            matrix: transform.into_inner(),
            inv_matrix: transform.inverse().into_inner(),
        }
    }

    pub fn transform_normal(&self, normal: &Normal3f) -> Normal3f {
        let (x, y, z) = (normal.x, normal.y, normal.z);
        let inverse = self.inv_matrix;

        Normal3f::new(
            inverse[(0, 0)] * x + inverse[(1, 0)] * y + inverse[(2, 0)] * z,
            inverse[(0, 1)] * x + inverse[(1, 1)] * y + inverse[(2, 1)] * z,
            inverse[(0, 2)] * x + inverse[(1, 2)] * y + inverse[(2, 2)] * z,
        )
        .normalize()
    }
}

macro_rules! impl_transform_mul_variant {
    ($self:ident,$other:ident; $withtype:ty => $result:block) => {
        impl Mul<$withtype> for Transform {
            type Output = $withtype;

            fn mul($self, $other: $withtype) -> $withtype {
                $result
            }
        }

        impl Mul<$withtype> for &Transform {
            type Output = $withtype;

            fn mul($self, $other: $withtype) -> $withtype {
                $result
            }
        }

        impl Mul<&$withtype> for Transform {
            type Output = $withtype;

            fn mul($self, $other: &$withtype) -> $withtype {
                $result
            }
        }

        impl Mul<&$withtype> for &Transform {
            type Output = $withtype;

            fn mul($self, $other: &$withtype) -> $withtype {
                $result
            }
        }
    };
}

impl_transform_mul_variant!(self, other; Transform => {
    Transform {
        matrix : self.matrix * other.matrix,
        inv_matrix: other.inv_matrix * self.inv_matrix,
    }
});

impl_transform_mul_variant!(self, vec; Vector3f => {
    let homogeneous = vec.to_homogeneous();
    (self.matrix * homogeneous).xyz()
});

impl_transform_mul_variant!(self, point; Point3f => {
    let homogeneous = point.to_homogeneous();
    Point3f::from((self.matrix * homogeneous).xyz())
});

impl_transform_mul_variant!(self, ray; Ray => {
    let mut transformed_ray = ray.clone();
    transformed_ray.update_with(self * ray.origin, self * ray.dir, false);
    transformed_ray
});

impl MulAssign for Transform {
    fn mul_assign(&mut self, rhs: Self) {
        self.matrix *= rhs.matrix;
        self.inv_matrix = rhs.inv_matrix * self.inv_matrix;
    }
}

// Different abstract representation of a transform
// used for scene configuration files
gen_enum_config!(TransformVariantConfig, {
    RawMatrix as "raw" : RawMatrixConfig,
    Scaling as "scaling" : ScalingConfig,
    Translation as "translation" : TranslationConfig,
    Rotation as "rotation" : RotationConfig,
    Lookat as "lookat" : LookatConfig,
});

gen_struct_config!(TransformConfig for Transform, {
    Vec<TransformVariantConfig> = vec![TransformVariantConfig::RawMatrix(RawMatrixConfig::default())]
});

// A raw matrix
gen_struct_config!(RawMatrixConfig, {
    #[serde(deserialize_with = "from_rows")]
    matrix : Matrix4f where "default_matrix" = Matrix4f::identity()
});

// A lookat transform interpreted as a left handed lookat transform but
// internally converted to a right handed lookat for the renderer
gen_struct_config!(LookatConfig, {
    origin: Point3f where "default_origin" = Point3f::new(0.0,0.0,-1.0),
    target: Point3f where "default_target" = Point3f::origin(),
    up: Vector3f where "default_up" = Vector3f::new(0.0,1.0,0.0)
});

// A translation transform from a vector
gen_struct_config!(TranslationConfig, { translate : Vector3f where "default_translate" = Vector3f::new(0.0,0.0,0.0) });
// A scaling transform from a vector
gen_struct_config!(ScalingConfig, { scale : Vector3f where "default_scale" = Vector3f::new(1.0,1.0,1.0) });
// A rotation transform from an angle and an axis
gen_struct_config!(RotationConfig, {
    axis : Vector3f where "default_axis" = Vector3f::new(0.0,0.0,1.0),
    angle : Float where "default_angle" = 0.0
});
