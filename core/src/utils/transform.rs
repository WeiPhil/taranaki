use std::{
    fmt::Display,
    ops::{Mul, MulAssign},
};

use super::Float;
use crate::{
    gen_enum_config, gen_struct_config, ray::Ray, utils::parsing::from_row_vectors,
    utils::vector::*,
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
    inv_matrix: Option<Matrix4f>,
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
                TransformVariantConfig::Scale(config) => Transform::scale(config.scale),
                TransformVariantConfig::Translate(config) => {
                    Transform::translation(config.translate)
                }
                TransformVariantConfig::Rotation(config) => {
                    Transform::axis_rotation(config.axis, config.angle)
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

    pub fn inverse(&mut self) -> &Matrix4f {
        if self.inv_matrix.is_none() {
            let inv_matrix = Transform3f::from_matrix_unchecked(self.matrix)
                .inverse()
                .into_inner();

            self.inv_matrix = Some(inv_matrix);
        }
        self.inv_matrix.as_ref().unwrap()
    }

    /// Returns a new inverse Transform
    pub fn inverse_transform(&self) -> Transform {
        Transform {
            matrix: Transform3f::from_matrix_unchecked(self.matrix)
                .inverse()
                .into_inner(),
            inv_matrix: Some(self.matrix),
        }
    }

    pub fn identity() -> Transform {
        Transform {
            matrix: Matrix4f::identity(),
            inv_matrix: Some(Matrix4f::identity()),
        }
    }

    pub fn raw(matrix: Matrix4f) -> Transform {
        Transform {
            matrix: Transform3f::from_matrix_unchecked(matrix).into_inner(),
            inv_matrix: None,
        }
    }

    pub fn translation(translation: Vector3f) -> Transform {
        Transform {
            matrix: na::convert::<Translation3f, Transform3f>(Translation3f::from(translation))
                .into_inner(),
            inv_matrix: None,
        }
    }

    pub fn scale(scale: Vector3f) -> Transform {
        Transform {
            matrix: Transform3f::from_matrix_unchecked(Matrix4f::new_nonuniform_scaling(&scale))
                .into_inner(),
            inv_matrix: None,
        }
    }

    pub fn uniform_scale(scale: Float) -> Transform {
        Transform {
            matrix: Transform3f::from_matrix_unchecked(Matrix4f::new_scaling(scale)).into_inner(),
            inv_matrix: None,
        }
    }

    pub fn axis_rotation(axis: Unit<Vector3f>, angle: Float) -> Transform {
        Transform {
            matrix: Transform3f::from_matrix_unchecked(
                Rotation3f::from_axis_angle(&axis, angle.to_radians()).to_homogeneous(),
            )
            .into_inner(),
            inv_matrix: None,
        }
    }

    pub fn lookat(origin: Point3f, target: Point3f, up: Vector3f) -> Transform {
        let lookat_inverse =
            Transform3f::from_matrix_unchecked(Matrix4f::look_at_rh(&origin, &target, &up));
        Transform {
            matrix: lookat_inverse.inverse().into_inner(),
            inv_matrix: Some(lookat_inverse.into_inner()),
        }
    }

    pub fn perspective(aspect: Float, fovy: Float, znear: Float, zfar: Float) -> Transform {
        Transform {
            matrix: Matrix4f::new_perspective(aspect, fovy, znear, zfar),
            inv_matrix: None,
        }
    }

    pub fn transform_normal(&mut self, normal: &Normal3f) -> Normal3f {
        let (x, y, z) = (normal.x, normal.y, normal.z);
        let inverse = self.inverse();

        Normal3f::new(
            inverse[(0, 0)] * x + inverse[(1, 0)] * y + inverse[(2, 0)] * z,
            inverse[(0, 1)] * x + inverse[(1, 1)] * y + inverse[(2, 1)] * z,
            inverse[(0, 2)] * x + inverse[(1, 2)] * y + inverse[(2, 2)] * z,
        )
        .normalize()
    }
}

/// Different abstract representation of a transform
/// used for scene configuration files
pub enum TransformVariant {
    RawMatrix(RawMatrix),
    Scale(Scale),
    Translate(Translate),
    Rotation(Rotation),
    Lookat(Lookat),
}

gen_struct_config!(TransformConfig for Transform, {
    Vec<TransformVariantConfig> = vec![TransformVariantConfig::RawMatrix(RawMatrixConfig::default())]
});

gen_enum_config!(TransformVariantConfig for TransformVariant, {
    RawMatrix as "raw" : RawMatrixConfig,
    Scale as "scale" : ScaleConfig,
    Translate as "translate" : TranslateConfig,
    Rotation as "rotation" : RotationConfig,
    Lookat as "lookat" : LookatConfig,
});

/// A raw matrix
#[derive(Debug)]
pub struct RawMatrix {
    matrix: Matrix4f,
}

gen_struct_config!(RawMatrixConfig for RawMatrix, {
    #[serde(deserialize_with = "from_row_vectors")]
    matrix : Matrix4f where "default_matrix" = Matrix4f::identity()
});

impl RawMatrix {
    pub fn new(config: RawMatrixConfig) -> RawMatrix {
        RawMatrix {
            matrix: config.matrix,
        }
    }
}

/// A lookat transform interpreted as a left handed lookat transform but
/// internally converted to a right handed lookat for the renderer
#[derive(Debug)]
pub struct Lookat {
    origin: Point3f,
    target: Point3f,
    up: Vector3f,
}

gen_struct_config!(LookatConfig for Lookat, {
    origin: Point3f where "default_origin" = Point3f::new(0.0,0.0,-1.0),
    target: Point3f where "default_target" = Point3f::origin(),
    up: Vector3f where "default_up" = Vector3f::new(0.0,1.0,0.0)
});

impl Lookat {
    pub fn new(config: LookatConfig) -> Lookat {
        Lookat {
            origin: config.origin,
            target: config.target,
            up: config.up,
        }
    }
}

/// A translation transform from a vector
#[derive(Debug)]
pub struct Translate {
    translate: Vector3f,
}

gen_struct_config!(TranslateConfig for Translate, { translate : Vector3f where "default_translate" = Vector3f::new(0.0,0.0,0.0) });

impl Translate {
    pub fn new(config: TranslateConfig) -> Translate {
        Translate {
            translate: config.translate,
        }
    }
}

/// A scaling transform from a vector
#[derive(Debug)]
pub struct Scale {
    scale: Vector3f,
}

gen_struct_config!(ScaleConfig for Scale, { scale : Vector3f where "default_scale" = Vector3f::new(1.0,1.0,1.0) });

impl Scale {
    pub fn new(config: ScaleConfig) -> Scale {
        Scale {
            scale: config.scale,
        }
    }
}

/// A rotation transform from a vector and an axis
#[derive(Debug)]
pub struct Rotation {
    axis: Unit<Vector3f>,
    angle: Float,
}

gen_struct_config!(RotationConfig for Rotation, {
    axis : Unit<Vector3f> where "default_axis" = Vector3f::z_axis(),
    angle : Float where "default_angle" = 0.0
});

impl Rotation {
    pub fn new(config: RotationConfig) -> Rotation {
        Rotation {
            axis: config.axis,
            angle: config.angle,
        }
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
    let matrix = self.matrix * other.matrix;
    Transform {
        matrix,
        inv_matrix: None,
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
        self.inv_matrix = None;
    }
}
