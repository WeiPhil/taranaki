use super::Float;
use crate::utils::parsing::from_row_vectors;
use crate::{gen_enum_config, gen_struct_config, utils::vector::*};
use na::{Affine3, Matrix4, Perspective3, Projective3, Rotation3, SimilarityMatrix3, Translation3};

/// Homogeneous coordinate matrices and projective transformations
pub type Matrix4f = Matrix4<Float>;
pub type Transform3f = Projective3<Float>;
pub type Affine3f = Affine3<Float>;
pub type SimilarityMatrix3f = SimilarityMatrix3<Float>;
pub type Translation3f = Translation3<Float>;
pub type Rotation3f = Rotation3<Float>;
pub type Perspective3f = Perspective3<Float>;

/// Different abstract representation of a transform
/// Mainly used for scene configuration files
pub enum TransformVariant {
    Raw(Matrix4f),
    Scale(Scale),
    Translate(Translate),
    Lookat(Lookat),
}

gen_enum_config!(TransformVariantConfig for TransformVariant, {
    #[serde(deserialize_with = "from_row_vectors")]
    Raw as "matrix" : Matrix4f,
    Scale as "scale" : ScaleConfig,
    Translate as "translate" : TranslateConfig,
    Lookat as "lookat" : LookatConfig,
});
/// A sequence of transform configs that can be converted into a final Transform3f automatically
#[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
pub struct TransformSequenceConfig(Vec<TransformVariantConfig>);

impl Default for TransformSequenceConfig {
    fn default() -> Self {
        TransformSequenceConfig(vec![TransformVariantConfig::Raw(Matrix4f::identity())])
    }
}

impl From<TransformVariantConfig> for Transform3f {
    fn from(transform_variant_config: TransformVariantConfig) -> Self {
        match transform_variant_config {
            TransformVariantConfig::Raw(matrix) => Transform3f::from_matrix_unchecked(matrix),
            TransformVariantConfig::Scale(scale_config) => Scale::from(scale_config).into(),
            TransformVariantConfig::Translate(translate_config) => {
                Translate::from(translate_config).into()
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

/// A lookat transform interpreted as a left handed lookat transform but
/// internally converted to a right handed lookat for the renderer
#[derive(Debug)]
pub struct Lookat {
    origin: Point3f,
    target: Point3f,
    up: Vector3f,
}

gen_struct_config!(LookatConfig for Lookat, {
    origin: Point3f = Point3f::new(0.0,0.0,-1.0),
    target: Point3f = Point3f::origin(),
    up: Vector3f = Vector3f::new(0.0,1.0,0.0)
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
pub struct Translate(Vector3f);

gen_struct_config!(TranslateConfig for Translate, { Vector3f = Vector3f::new(0.0,0.0,0.0) });

impl Translate {
    pub fn new(config: TranslateConfig) -> Translate {
        Translate(config.0)
    }
}

impl From<Translate> for Transform3f {
    fn from(translation: Translate) -> Self {
        na::convert(Translation3f::from(translation.0))
    }
}

/// A scaling transform from a vector
#[derive(Debug)]
pub struct Scale(Vector3f);

gen_struct_config!(ScaleConfig for Scale, { Vector3f = Vector3f::new(0.0,0.0,0.0) });

impl Scale {
    pub fn new(config: ScaleConfig) -> Scale {
        Scale(config.0)
    }
}

impl From<Scale> for Transform3f {
    fn from(scaling: Scale) -> Self {
        Transform3f::from_matrix_unchecked(Matrix4f::new_nonuniform_scaling(&scaling.0))
    }
}
