use crate::textures::ConstantTextureConfig;
use crate::textures::TextureConfig;
use crate::{
    accel::ShapeAccelConfig,
    base::{
        spectrum::rgb::RgbSpectrum,
        transform::Matrix4f,
        vector::Color3f,
        vector::{Vector2f, Vector3f},
        Float,
    },
    shapes::ShapeConfig,
};
use serde::de;
use serde::de::{MapAccess, SeqAccess, Visitor};

use serde::{Deserialize, Deserializer};

/// This specialized deserializer can both handle generic TextureConfigs as well as
/// a reflectance spectra which is converted to a constant textures
pub fn texture_or_reflectance_spectrum<'de, D>(deserializer: D) -> Result<TextureConfig, D::Error>
where
    D: Deserializer<'de>,
{
    // We can both parse a texture config or an array using this specialized deserializer
    struct TextureConfigOrReflectanceSpectrum;

    impl<'de> Visitor<'de> for TextureConfigOrReflectanceSpectrum {
        type Value = TextureConfig;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("a float, spectrum or texture struct is expected")
        }

        fn visit_f32<E>(self, v: f32) -> Result<TextureConfig, E>
        where
            E: de::Error,
        {
            Ok(TextureConfig::Constant(ConstantTextureConfig::new(
                RgbSpectrum::Reflectance {
                    rgb: Color3f::repeat(v as Float),
                },
            )))
        }

        fn visit_f64<E>(self, v: f64) -> Result<TextureConfig, E>
        where
            E: de::Error,
        {
            Ok(TextureConfig::Constant(ConstantTextureConfig::new(
                RgbSpectrum::Reflectance {
                    rgb: Color3f::repeat(v as Float),
                },
            )))
        }

        // Visitor for a sequence, implemented by nalgebra and allowing us to construct
        // the desired ConstantTextureConfig from an array
        fn visit_seq<A>(self, seq: A) -> Result<TextureConfig, A::Error>
        where
            A: SeqAccess<'de>,
        {
            let res: Result<Color3f, A::Error> =
                Deserialize::deserialize(serde::de::value::SeqAccessDeserializer::new(seq));

            match res {
                Err(err) => Err(err),
                Ok(rgb) => Ok(TextureConfig::Constant(ConstantTextureConfig::new(
                    RgbSpectrum::Reflectance { rgb },
                ))),
            }
        }

        // Visitor for a classic struct
        fn visit_map<M>(self, map: M) -> Result<TextureConfig, M::Error>
        where
            M: MapAccess<'de>,
        {
            Deserialize::deserialize(serde::de::value::MapAccessDeserializer::new(map))
        }
    }

    deserializer.deserialize_any(TextureConfigOrReflectanceSpectrum)
}

/// This specialized deserializer can both handle generic TextureConfigs as well as
/// an illuminant spectra which is converted to a constant textures
pub fn texture_or_illuminant_spectrum<'de, D>(deserializer: D) -> Result<TextureConfig, D::Error>
where
    D: Deserializer<'de>,
{
    // We can both parse a texture config or an array using this specialized deserializer
    struct TextureConfigOrIlluminantSpectrum;

    impl<'de> Visitor<'de> for TextureConfigOrIlluminantSpectrum {
        type Value = TextureConfig;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("a float, spectrum or texture struct is expected")
        }

        fn visit_f32<E>(self, v: f32) -> Result<TextureConfig, E>
        where
            E: de::Error,
        {
            Ok(TextureConfig::Constant(ConstantTextureConfig::new(
                RgbSpectrum::Illuminant {
                    rgb: Color3f::repeat(v as Float),
                },
            )))
        }

        fn visit_f64<E>(self, v: f64) -> Result<TextureConfig, E>
        where
            E: de::Error,
        {
            Ok(TextureConfig::Constant(ConstantTextureConfig::new(
                RgbSpectrum::Illuminant {
                    rgb: Color3f::repeat(v as Float),
                },
            )))
        }

        // Visitor for a sequence, implemented by nalgebra and allowing us to construct
        // the desired ConstantTextureConfig from an array
        fn visit_seq<A>(self, seq: A) -> Result<TextureConfig, A::Error>
        where
            A: SeqAccess<'de>,
        {
            let res: Result<Color3f, A::Error> =
                Deserialize::deserialize(serde::de::value::SeqAccessDeserializer::new(seq));

            match res {
                Err(err) => Err(err),
                Ok(rgb) => Ok(TextureConfig::Constant(ConstantTextureConfig::new(
                    RgbSpectrum::Illuminant { rgb },
                ))),
            }
        }

        // Visitor for a classic struct
        fn visit_map<M>(self, map: M) -> Result<TextureConfig, M::Error>
        where
            M: MapAccess<'de>,
        {
            Deserialize::deserialize(serde::de::value::MapAccessDeserializer::new(map))
        }
    }

    deserializer.deserialize_any(TextureConfigOrIlluminantSpectrum)
}

/// This specialized deserializer can both handle generic TextureConfigs as well as
/// a reflectance spectra which is converted to a constant textures
pub fn reflectance_rgb_or_rgb_spectrum_config<'de, D>(
    deserializer: D,
) -> Result<RgbSpectrum, D::Error>
where
    D: Deserializer<'de>,
{
    // We can both parse a texture config or an array using this specialized deserializer
    struct ReflectanceRgbOrRgbSpectrum;

    impl<'de> Visitor<'de> for ReflectanceRgbOrRgbSpectrum {
        type Value = RgbSpectrum;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("spectrum config or rgb")
        }

        fn visit_f32<E>(self, v: f32) -> Result<RgbSpectrum, E>
        where
            E: de::Error,
        {
            Ok(RgbSpectrum::Reflectance {
                rgb: Color3f::repeat(v as Float),
            })
        }

        fn visit_f64<E>(self, v: f64) -> Result<RgbSpectrum, E>
        where
            E: de::Error,
        {
            Ok(RgbSpectrum::Reflectance {
                rgb: Color3f::repeat(v as Float),
            })
        }

        // Visitor for a sequence, implemented by nalgebra and allowing us to construct
        // the desired ConstantTextureConfig from an array
        fn visit_seq<A>(self, seq: A) -> Result<RgbSpectrum, A::Error>
        where
            A: SeqAccess<'de>,
        {
            let res: Result<Color3f, A::Error> =
                Deserialize::deserialize(serde::de::value::SeqAccessDeserializer::new(seq));

            match res {
                Err(err) => Err(err),
                Ok(rgb) => Ok(RgbSpectrum::Reflectance { rgb }),
            }
        }

        // Visitor for a classic struct
        fn visit_map<M>(self, map: M) -> Result<RgbSpectrum, M::Error>
        where
            M: MapAccess<'de>,
        {
            Deserialize::deserialize(serde::de::value::MapAccessDeserializer::new(map))
        }
    }

    deserializer.deserialize_any(ReflectanceRgbOrRgbSpectrum)
}

/// This specialized deserializer can both handle generic TextureConfigs as well as
/// a reflectance spectra which is converted to a constant textures
pub fn illuminant_rgb_or_rgb_spectrum_config<'de, D>(
    deserializer: D,
) -> Result<RgbSpectrum, D::Error>
where
    D: Deserializer<'de>,
{
    // We can both parse a texture config or an array using this specialized deserializer
    struct IlluminantRgbOrRgbSpectrum;

    impl<'de> Visitor<'de> for IlluminantRgbOrRgbSpectrum {
        type Value = RgbSpectrum;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("a float, spectrum config or rgb")
        }

        fn visit_f32<E>(self, v: f32) -> Result<RgbSpectrum, E>
        where
            E: de::Error,
        {
            Ok(RgbSpectrum::Illuminant {
                rgb: Color3f::repeat(v as Float),
            })
        }

        fn visit_f64<E>(self, v: f64) -> Result<RgbSpectrum, E>
        where
            E: de::Error,
        {
            Ok(RgbSpectrum::Illuminant {
                rgb: Color3f::repeat(v as Float),
            })
        }

        // Visitor for a sequence, implemented by nalgebra and allowing us to construct
        // the desired ConstantTextureConfig from an array
        fn visit_seq<A>(self, seq: A) -> Result<RgbSpectrum, A::Error>
        where
            A: SeqAccess<'de>,
        {
            let res: Result<Color3f, A::Error> =
                Deserialize::deserialize(serde::de::value::SeqAccessDeserializer::new(seq));

            match res {
                Err(err) => Err(err),
                Ok(rgb) => Ok(RgbSpectrum::Illuminant { rgb }),
            }
        }

        // Visitor for a classic struct
        fn visit_map<M>(self, map: M) -> Result<RgbSpectrum, M::Error>
        where
            M: MapAccess<'de>,
        {
            Deserialize::deserialize(serde::de::value::MapAccessDeserializer::new(map))
        }
    }

    deserializer.deserialize_any(IlluminantRgbOrRgbSpectrum)
}

/// Deserialize from an array of 2 float or a single float
pub fn array2f_or_float<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vector2f, D::Error> {
    Ok(match toml::Value::deserialize(deserializer)? {
        toml::Value::Float(float) => Vector2f::repeat(float as Float),
        toml::Value::Integer(int) => Vector2f::repeat(int as Float),
        toml::Value::Array(vec) => {
            if let (Ok(val0), Ok(val1)) = (
                vec[0].clone().try_into::<Float>(),
                vec[1].clone().try_into::<Float>(),
            ) {
                return Ok(Vector2f::new(val0, val1));
            } else {
                return Err(de::Error::custom(
                    "Expected an array of two float or a single float",
                ));
            }
        }
        _ => {
            return Err(de::Error::custom(
                "Expected an array of two float or a single float",
            ))
        }
    })
}

/// Deserialize from an array of 3 float or a single float
pub fn array3f_or_float<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vector3f, D::Error> {
    Ok(match toml::Value::deserialize(deserializer)? {
        toml::Value::Float(float) => Vector3f::repeat(float as Float),
        toml::Value::Integer(int) => Vector3f::repeat(int as Float),
        toml::Value::Array(vec) => {
            if let (Ok(val0), Ok(val1), Ok(val2)) = (
                vec[0].clone().try_into::<Float>(),
                vec[1].clone().try_into::<Float>(),
                vec[2].clone().try_into::<Float>(),
            ) {
                return Ok(Vector3f::new(val0, val1, val2));
            } else {
                return Err(de::Error::custom(
                    "Expected an array of three float or a single float",
                ));
            }
        }
        _ => {
            return Err(de::Error::custom(
                "Expected an array of three float or a single float",
            ))
        }
    })
}

/// This allows a more intuitive 4x4 matrices deserialisation in scene files
pub fn matrix_4x4<'de, D>(deserializer: D) -> Result<Matrix4f, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Matrix4x4 {
        ArrayOfArray([[Float; 4]; 4]),
        Array([Float; 16]),
    }

    let res: Result<Matrix4x4, _> = Deserialize::deserialize(deserializer);

    let matrix = match res {
        Ok(Matrix4x4::ArrayOfArray(array_of_arrays)) => {
            Matrix4f::from_iterator(array_of_arrays.iter().flat_map(|a| a.to_vec()))
        }
        Ok(Matrix4x4::Array(array)) => Matrix4f::from_iterator(array.to_vec().into_iter()),
        Err(_) => {
            return Err(de::Error::custom(
                "Expected a 4x4 matrix as a vector of arrays or a single array in row major",
            ))
        }
    };
    Ok(matrix)
}

/// This allows to deserialize the default acceleration when a vector of shape config is given
pub fn default_accel_or_shape_vec<'de, D>(deserializer: D) -> Result<ShapeAccelConfig, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum SceneShapes {
        AsAccelConfig(ShapeAccelConfig),
        AsVecShapeConfig(Vec<ShapeConfig>),
    }

    let res: Result<SceneShapes, _> = Deserialize::deserialize(deserializer);

    let matrix =
        match res {
            Ok(SceneShapes::AsAccelConfig(accel_config)) => accel_config,
            Ok(SceneShapes::AsVecShapeConfig(shape_configs)) => {
                let mut default_accel_config = ShapeAccelConfig::default();

                match &mut default_accel_config {
                    ShapeAccelConfig::KdTree(accel_config) => accel_config.shapes = shape_configs,
                    ShapeAccelConfig::Bvh(accel_config) => accel_config.shapes = shape_configs,
                    ShapeAccelConfig::Plain(accel_config) => accel_config.shapes = shape_configs,
                }
                default_accel_config
            }
            Err(_) => return Err(de::Error::custom(
                "Expected a vector of shape configuration or a shape acceleration data-structure",
            )),
        };
    Ok(matrix)
}
