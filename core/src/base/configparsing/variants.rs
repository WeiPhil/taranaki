use crate::base::{
    spectrum::rgb::RgbSpectrumConfig,
    transform::Matrix4f,
    vector::Color3f,
    vector::{Vector2f, Vector3f},
    Float,
};
use crate::textures::ConstantTextureConfig;
use crate::textures::TextureConfig;
use serde::de;
use serde::de::{MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};

/// This allows a more intuitive 4x4 matrices deserialisation in scene files
pub fn rows<'de, D>(deserializer: D) -> Result<Matrix4f, D::Error>
where
    D: Deserializer<'de>,
{
    let s: [[Float; 4]; 4] = Deserialize::deserialize(deserializer)?;
    // do better hex decoding than this
    Ok(Matrix4f::from_rows(&[
        s[0].into(),
        s[1].into(),
        s[2].into(),
        s[3].into(),
    ]))
}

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
            formatter.write_str("spectrum or texture struct")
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
                Ok(rgb) => Ok(TextureConfig::Constant(ConstantTextureConfig {
                    value: RgbSpectrumConfig::Reflectance { rgb },
                })),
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
            formatter.write_str("spectrum or texture struct")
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
                Ok(rgb) => Ok(TextureConfig::Constant(ConstantTextureConfig {
                    value: RgbSpectrumConfig::Illuminant { rgb },
                })),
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
) -> Result<RgbSpectrumConfig, D::Error>
where
    D: Deserializer<'de>,
{
    // We can both parse a texture config or an array using this specialized deserializer
    struct ReflectanceRgbOrRgbSpectrumConfig;

    impl<'de> Visitor<'de> for ReflectanceRgbOrRgbSpectrumConfig {
        type Value = RgbSpectrumConfig;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("spectrum config or rgb")
        }

        // Visitor for a sequence, implemented by nalgebra and allowing us to construct
        // the desired ConstantTextureConfig from an array
        fn visit_seq<A>(self, seq: A) -> Result<RgbSpectrumConfig, A::Error>
        where
            A: SeqAccess<'de>,
        {
            let res: Result<Color3f, A::Error> =
                Deserialize::deserialize(serde::de::value::SeqAccessDeserializer::new(seq));

            match res {
                Err(err) => Err(err),
                Ok(rgb) => Ok(RgbSpectrumConfig::Reflectance { rgb }),
            }
        }

        // Visitor for a classic struct
        fn visit_map<M>(self, map: M) -> Result<RgbSpectrumConfig, M::Error>
        where
            M: MapAccess<'de>,
        {
            Deserialize::deserialize(serde::de::value::MapAccessDeserializer::new(map))
        }
    }

    deserializer.deserialize_any(ReflectanceRgbOrRgbSpectrumConfig)
}

/// This specialized deserializer can both handle generic TextureConfigs as well as
/// a reflectance spectra which is converted to a constant textures
pub fn illuminant_rgb_or_rgb_spectrum_config<'de, D>(
    deserializer: D,
) -> Result<RgbSpectrumConfig, D::Error>
where
    D: Deserializer<'de>,
{
    // We can both parse a texture config or an array using this specialized deserializer
    struct IlluminantRgbOrRgbSpectrumConfig;

    impl<'de> Visitor<'de> for IlluminantRgbOrRgbSpectrumConfig {
        type Value = RgbSpectrumConfig;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("spectrum config or rgb")
        }

        // Visitor for a sequence, implemented by nalgebra and allowing us to construct
        // the desired ConstantTextureConfig from an array
        fn visit_seq<A>(self, seq: A) -> Result<RgbSpectrumConfig, A::Error>
        where
            A: SeqAccess<'de>,
        {
            let res: Result<Color3f, A::Error> =
                Deserialize::deserialize(serde::de::value::SeqAccessDeserializer::new(seq));

            match res {
                Err(err) => Err(err),
                Ok(rgb) => Ok(RgbSpectrumConfig::Illuminant { rgb }),
            }
        }

        // Visitor for a classic struct
        fn visit_map<M>(self, map: M) -> Result<RgbSpectrumConfig, M::Error>
        where
            M: MapAccess<'de>,
        {
            Deserialize::deserialize(serde::de::value::MapAccessDeserializer::new(map))
        }
    }

    deserializer.deserialize_any(IlluminantRgbOrRgbSpectrumConfig)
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
