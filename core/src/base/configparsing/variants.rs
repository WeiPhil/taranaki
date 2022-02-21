use crate::{
    accel::ShapeAccelConfig,
    base::{
        microfacet::MicrofacetDistType,
        spectrum::SpectrumType,
        transform::Matrix4f,
        vector::{Color3f, Vector2f, Vector3f},
        Float,
    },
    shapes::ShapeConfig,
    textures::{constantspectrum::SpectrumDisplayMode, ConstantSpectrumConfig, TextureConfig},
};
use serde::{
    de,
    de::{MapAccess, SeqAccess, Visitor},
};

use serde::{Deserialize, Deserializer};

/// This specialized deserializer can both handle generic TextureConfigs as well as
/// a reflectance spectra which is converted to a constant spectrum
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
            Ok(ConstantSpectrumConfig::new(
                Color3f::repeat(v as Float),
                SpectrumType::Reflectance,
                SpectrumDisplayMode::Wheel,
            )
            .into())
        }

        fn visit_f64<E>(self, v: f64) -> Result<TextureConfig, E>
        where
            E: de::Error,
        {
            Ok(ConstantSpectrumConfig::new(
                Color3f::repeat(v as Float),
                SpectrumType::Reflectance,
                SpectrumDisplayMode::Wheel,
            )
            .into())
        }

        // Visitor for a sequence, implemented by nalgebra and allowing us to construct
        // the desired ConstantSpectrumConfig from an array
        fn visit_seq<A>(self, seq: A) -> Result<TextureConfig, A::Error>
        where
            A: SeqAccess<'de>,
        {
            let res: Result<Color3f, A::Error> =
                Deserialize::deserialize(serde::de::value::SeqAccessDeserializer::new(seq));

            match res {
                Err(err) => Err(err),
                Ok(rgb) => Ok(ConstantSpectrumConfig::new(
                    rgb,
                    SpectrumType::Reflectance,
                    SpectrumDisplayMode::Wheel,
                )
                .into()),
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
/// a illuminant spectra which is converted to a constant spectrum
pub fn texture_or_illuminant_spectrum<'de, D>(deserializer: D) -> Result<TextureConfig, D::Error>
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
            Ok(ConstantSpectrumConfig::new(
                Color3f::repeat(v as Float),
                SpectrumType::Reflectance,
                SpectrumDisplayMode::Wheel,
            )
            .into())
        }

        fn visit_f64<E>(self, v: f64) -> Result<TextureConfig, E>
        where
            E: de::Error,
        {
            Ok(ConstantSpectrumConfig::new(
                Color3f::repeat(v as Float),
                SpectrumType::Reflectance,
                SpectrumDisplayMode::Wheel,
            )
            .into())
        }

        // Visitor for a sequence, implemented by nalgebra and allowing us to construct
        // the desired ConstantSpectrumConfig from an array
        fn visit_seq<A>(self, seq: A) -> Result<TextureConfig, A::Error>
        where
            A: SeqAccess<'de>,
        {
            let res: Result<Color3f, A::Error> =
                Deserialize::deserialize(serde::de::value::SeqAccessDeserializer::new(seq));

            match res {
                Err(err) => Err(err),
                Ok(rgb) => Ok(ConstantSpectrumConfig::new(
                    rgb,
                    SpectrumType::Reflectance,
                    SpectrumDisplayMode::Wheel,
                )
                .into()),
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

/// This specialized deserializer can both handle Constant Spectrum Configs or
/// a reflectance spectra
pub fn spectrum_config_or_reflectance_rgb<'de, D>(
    deserializer: D,
) -> Result<ConstantSpectrumConfig, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum SpectrumConfigOrReflectanceRgb {
        Rgb(Color3f),
        ConstantConfig(ConstantSpectrumConfig),
    }

    let res: Result<SpectrumConfigOrReflectanceRgb, _> = Deserialize::deserialize(deserializer);

    let config = match res {
        Ok(SpectrumConfigOrReflectanceRgb::Rgb(rgb)) => {
            ConstantSpectrumConfig::new(rgb, SpectrumType::Reflectance, SpectrumDisplayMode::Wheel)
        }
        Ok(SpectrumConfigOrReflectanceRgb::ConstantConfig(array)) => array,
        Err(_) => {
            return Err(de::Error::custom(
                "Expected a 4x4 matrix as a vector of arrays or a single array in row major",
            ))
        }
    };
    Ok(config)
}

/// This specialized deserializer can both handle Constant Spectrum Configs or
/// a reflectance spectra
pub fn spectrum_config_or_illuminant_rgb<'de, D>(
    deserializer: D,
) -> Result<ConstantSpectrumConfig, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum SpectrumConfigOrIlluminantRgb {
        Rgb(Color3f),
        ConstantConfig(ConstantSpectrumConfig),
    }

    let res: Result<SpectrumConfigOrIlluminantRgb, _> = Deserialize::deserialize(deserializer);

    let config = match res {
        Ok(SpectrumConfigOrIlluminantRgb::Rgb(rgb)) => {
            ConstantSpectrumConfig::new(rgb, SpectrumType::Illuminant, SpectrumDisplayMode::Wheel)
        }
        Ok(SpectrumConfigOrIlluminantRgb::ConstantConfig(array)) => array,
        Err(_) => {
            return Err(de::Error::custom(
                "Expected a 4x4 matrix as a vector of arrays or a single array in row major",
            ))
        }
    };
    Ok(config)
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

/// Helper to safely parse microfacet distributions
pub fn from_microfacet_dist_type<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<MicrofacetDistType, D::Error> {
    match toml::Value::deserialize(deserializer)? {
        toml::Value::String(value) => match value.to_ascii_lowercase().as_ref() {
            "ggx" => Ok(MicrofacetDistType::Ggx),
            "beckmann" => Ok(MicrofacetDistType::Beckmann),
            _ => Err(de::Error::custom(
                "MicrofacetDistType : expected one of 'ggx' or 'beckmann'",
            )),
        },
        _ => Err(de::Error::custom(
            "MicrofacetDistType : expected one of 'ggx' or 'beckmann'",
        )),
    }
}
