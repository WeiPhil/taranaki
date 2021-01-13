use super::Float;
use crate::{gen_enum_config, gen_struct_config, utils::vector::*};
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

/// Different abstract representation of a transform
/// Mainly used for scene configuration files
pub enum TransformVariant {
    Raw(RawMatrix),
    Scale(Scale),
    Translate(Translate),
    Rotation(Rotation),
    Lookat(Lookat),
}

gen_enum_config!(TransformVariantConfig for TransformVariant, {
    // #[serde(deserialize_with = "from_row_vectors")]
    Raw as "raw" : RawMatrixConfig,
    Scale as "scale" : ScaleConfig,
    Translate as "translate" : TranslateConfig,
    Rotation as "rotation" : RotationConfig,
    Lookat as "lookat" : LookatConfig,
});
/// A sequence of transform configs that can be converted into a final Transform3f automatically
#[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
pub struct TransformSequenceConfig(Vec<TransformVariantConfig>);

impl Default for TransformSequenceConfig {
    fn default() -> Self {
        TransformSequenceConfig(vec![
            TransformVariantConfig::Raw(RawMatrixConfig::default()),
        ])
    }
}

impl From<TransformVariantConfig> for Transform3f {
    fn from(transform_variant_config: TransformVariantConfig) -> Self {
        match transform_variant_config {
            TransformVariantConfig::Raw(raw_matrix_config) => {
                RawMatrix::from(raw_matrix_config).into()
            }
            TransformVariantConfig::Scale(scale_config) => Scale::from(scale_config).into(),
            TransformVariantConfig::Translate(translate_config) => {
                Translate::from(translate_config).into()
            }
            TransformVariantConfig::Rotation(rotation_config) => {
                Rotation::from(rotation_config).into()
            }
            TransformVariantConfig::Lookat(lookat_config) => Lookat::from(lookat_config).into(),
        }
    }
}

impl From<TransformSequenceConfig> for Transform3f {
    fn from(transform_configs: TransformSequenceConfig) -> Self {
        let mut transform = Transform3f::identity();
        for transform_config in transform_configs.0 {
            let next_transform: Transform3f = transform_config.into();
            transform *= next_transform;
        }
        transform
    }
}

/// A raw matrix
#[derive(Debug)]
pub struct RawMatrix {
    raw: Matrix4f,
}

gen_struct_config!(RawMatrixConfig for RawMatrix, { raw : Matrix4f where "default_raw" = Matrix4f::identity() });

impl RawMatrix {
    pub fn new(config: RawMatrixConfig) -> RawMatrix {
        RawMatrix { raw: config.raw }
    }
}

impl From<RawMatrix> for Transform3f {
    fn from(matrix: RawMatrix) -> Self {
        Transform3f::from_matrix_unchecked(matrix.raw)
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

impl From<Lookat> for Transform3f {
    fn from(lookat: Lookat) -> Self {
        Transform3f::from_matrix_unchecked(Matrix4f::look_at_rh(
            &lookat.origin,
            &lookat.target,
            &lookat.up,
        ))
        .inverse()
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

impl From<Translate> for Transform3f {
    fn from(translation: Translate) -> Self {
        na::convert(Translation3f::from(translation.translate))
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

impl From<Scale> for Transform3f {
    fn from(scaling: Scale) -> Self {
        Transform3f::from_matrix_unchecked(Matrix4f::new_nonuniform_scaling(&scaling.scale))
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

impl From<Rotation> for Transform3f {
    fn from(rotation: Rotation) -> Self {
        Transform3f::from_matrix_unchecked(
            Rotation3f::from_axis_angle(&rotation.axis, rotation.angle.to_radians())
                .to_homogeneous(),
        )
    }
}
