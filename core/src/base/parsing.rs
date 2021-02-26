use super::{
    spectrum::SpectrumConfig,
    transform::Matrix4f,
    vector::{Vector2f, Vector3f},
    Float,
};
use crate::base::vector::Color3f;
use crate::textures::ConstantTextureConfig;
use crate::textures::TextureConfig;
use serde::de;
use serde::de::{MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};

/// TODO: niceer explanation, examples
///
/// Create a configuration structure for a given struct.
/// The given struct must have a new constructor taking as a single argument the configuration structure  
#[macro_export]
macro_rules! gen_struct_config {
    // Anonymous struct
    ( $configstructname:ident for $structname:ident,  { $(#[$serdemetas:meta]),* $typename:ty = $defaultvalue:expr }  ) => {
        #[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
        pub struct $configstructname( $(#[$serdemetas])* $typename);

        impl $configstructname {
            pub fn new() -> Self {
                $configstructname( $defaultvalue)
            }
        }

        impl Default for $configstructname {
            fn default() -> Self {
                $configstructname( $defaultvalue)
            }
        }

        impl From<$configstructname> for $structname {
            /// Create a new struct from a given configuration
            fn from(config: $configstructname) -> $structname {
                $structname::new(config)
            }
        }

    };
    // Struct without any member
    ( $configstructname:ident for $structname:ident) => {
        #[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
        pub struct $configstructname;

        impl $configstructname {
            pub fn new() -> $configstructname {
                $configstructname {}
            }
        }

        impl Default for $configstructname {
            fn default() -> $configstructname {
                $configstructname {}
            }
        }

        impl From<$configstructname> for $structname {
            /// Create a new struct from a given configuration
            fn from(_config: $configstructname) -> $structname {
                $structname {}
            }
        }

    };
    // General case
    ( $configstructname:ident for $structname:ident,  { $( $(#[$serdemetas:meta]),* $param:ident : $typename:ty where $paramliteral:literal = $defaultvalue:expr ),* $(,)? }  ) => {

        $(
            paste!{
            pub fn [<default_ $param>]() -> $typename{
                $defaultvalue
            }
            }
        )*

        #[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
        pub struct $configstructname {
            $(
            $(#[$serdemetas])*
            #[serde(default = $paramliteral ) ]
            pub $param: $typename ,
            )*
        }

        impl $configstructname {
            pub fn new( $( $param : $typename ),* ) -> Self {
                $configstructname {
                    $($param),*
                }
             }
        }

        impl Default for $configstructname {
            fn default() -> Self {
                $configstructname {
                    $($param: $defaultvalue,)*
                }
            }
        }

        impl From<$configstructname> for $structname {
            /// Create a new struct from a given configuration
            fn from(config: $configstructname) -> $structname {
                $structname::new(config)
            }
        }
    };
    // General case with custom output for constructor
    ( $configstructname:ident for $structname:ident -> $outputtype:ty,  { $( $(#[$serdemetas:meta]),* $param:ident : $typename:ty where $paramliteral:literal = $defaultvalue:expr ),* $(,)? }  ) => {

        $(
            paste!{
            pub fn [<default_ $param>]() -> $typename{
                $defaultvalue
            }
            }
        )*

        #[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
        pub struct $configstructname {
            $(
            $(#[$serdemetas])*
            #[serde(default = $paramliteral ) ]
            pub $param: $typename ,
            )*
        }

        impl $configstructname {
            pub fn new( $( $param : $typename ),* ) -> Self {
                $configstructname {
                    $($param),*
                }
             }
        }

        impl Default for $configstructname {
            fn default() -> Self {
                $configstructname {
                    $($param: $defaultvalue,)*
                }
            }
        }

        impl From<$configstructname> for $structname {
            /// Create a new struct from a given configuration
            fn from(config: $configstructname) -> $structname {
                $structname::new(config)
            }
        }

        impl From<$configstructname> for $outputtype {
            /// Create a new struct from a given configuration
            fn from(config: $configstructname) -> $outputtype {
                $structname::new(config)
            }
        }
    };
    // Variants without any associated struct
    // Anonymous struct without associated struct
    ( $configstructname:ident,  { $(#[$serdemetas:meta]),* $typename:ty = $defaultvalue:expr }  ) => {
        #[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
        pub struct $configstructname( $(#[$serdemetas])* $typename);

        impl $configstructname {
            pub fn new() -> Self {
                $configstructname( $defaultvalue)
            }
        }

        impl Default for $configstructname {
            fn default() -> Self {
                $configstructname( $defaultvalue)
            }
        }

    };
    // Struct without any member and without associated struct
    ( $configstructname:ident) => {
        #[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
        pub struct $configstructname;

        impl $configstructname {
            pub fn new() -> Self {
                $configstructname {}
            }
        }

        impl Default for $configstructname {
            fn default() -> Self {
                $configstructname {}
            }
        }
    };
    // General case without associated struct
    ( $configstructname:ident,  { $( $(#[$serdemetas:meta]),* $param:ident : $typename:ty where $paramliteral:literal = $defaultvalue:expr ),* $(,)? }  ) => {

        $(
            paste!{
                pub fn [<default_ $param>]() -> $typename{
                    $defaultvalue
                }
            }
        )*

        #[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
        pub struct $configstructname {
            $(
            $(#[$serdemetas])*
            #[serde(default = $paramliteral ) ]
            pub $param: $typename ,
            )*
        }

        impl $configstructname {
            #[allow(dead_code)] // Not all config struct necesarly need this
            pub fn new( $( $param : $typename ),* ) -> Self {
                $configstructname {
                    $($param),*
                }
             }
        }

        impl Default for $configstructname {
            fn default() -> Self {
                $configstructname {
                    $($param: $defaultvalue,)*
                }
            }
        }
    };
}

/// Create a configuration structure for a given struct.
/// The given struct must have all the corresponding fields (either as configs or identical) in the `new` constructor.
/// Conversion from configuration structures are automatically performed when needed (e.g TextureConfig -> Texture)
/// Note that this cannot be used for container types (e.g. Option<>, Arc<>, etc..), `gen_struct_config` should be used in place.
#[macro_export]
macro_rules! gen_struct_config_with_attributes {
    // Anonymous struct
    ( $configstructname:ident for $structname:ident,  { $(#[$serdemetas:meta]),* $typename:ty = $defaultvalue:expr } ) => {
        #[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
        pub struct $configstructname($(#[$serdemetas])* $typename);

        impl $configstructname {
            pub fn new() -> Self {
                $configstructname( $defaultvalue)
            }
        }

        impl Default for $configstructname {
            fn default() -> Self {
                $configstructname( $defaultvalue)
            }
        }

        impl From<$configstructname> for $structname {
            /// Create a new struct from a given configuration
            fn from(config: $configstructname) -> $structname {
                $structname(config.0.into())
            }
        }

    };
    // General case
    ( $configstructname:ident for $structname:ident,  { $( $(#[$serdemetas:meta]),* $param:ident : $typename:ty = $defaultvalue:expr ),* $(,)? }  ) => {

        #[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
        pub struct $configstructname {
            $(
            $(#[$serdemetas])*
            pub $param: $typename ,
            )*
        }

        impl $configstructname {
            pub fn new($($param: $typename ),*) -> Self {
                $configstructname {
                    $($param),*
                }
             }
        }

        impl Default for $configstructname {
            fn default() -> Self {
                $configstructname {
                    $($param: $defaultvalue,)*
                }
             }
        }

        impl From<$configstructname> for $structname {
            /// Create a new struct from a given configuration
            fn from(config: $configstructname) -> $structname {
                $structname::new(
                    $( From::<$typename>::from(config.$param) ),*
                )
            }
        }
    };
}

/// TODO: nice explanation, examples
#[macro_export]
macro_rules! gen_enum_config {
    // For enumarated enums (not holding any inner type)
    ( $enumnameconfig:ident for $enumname:ident, { $( $(#[$serdemetas:meta]),* $enumattribute:ident as $strname:tt ),* $(,)? } ) => {
        #[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
        #[serde(tag = "type")]
        pub enum $enumnameconfig {
            $(
            #[serde(rename = $strname)]
            $(#[$serdemetas])*
            $enumattribute,
            )*
        }

        impl From<$enumnameconfig> for $enumname {
            /// Create a new enum from a given configuration
            fn from(config: $enumnameconfig) -> $enumname {
                match config{
                    $($enumnameconfig::$enumattribute => $enumname::$enumattribute ,)*
                }
            }
        }
    };

    ( $enumnameconfig:ident for $enumname:ident, { $( $(#[$serdemetas:meta]),* $enumattribute:ident as $strname:tt : $configtypename:ty ),* $(,)? }  ) => {
        #[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
        #[serde(tag = "type")]
        pub enum $enumnameconfig {
            $(
            #[serde(rename = $strname)]
            $(#[$serdemetas])*
            $enumattribute($configtypename),
            )*
        }

        $(
            impl From<$configtypename> for $enumnameconfig {
                /// Create a new enum from a given configuration
                fn from(config: $configtypename) -> $enumnameconfig {
                    $enumnameconfig::$enumattribute(config)
                }
            }
        )*

        impl From<$enumnameconfig> for $enumname {
            /// Create a new enum from a given configuration
            fn from(config: $enumnameconfig) -> $enumname {
                match config{
                    $($enumnameconfig::$enumattribute(enum_config) => $enumname::$enumattribute(<$configtypename>::from(enum_config).into()) ,)*
                }
            }
        }
    };
    // Variants without an associated enum
    // For enumarated enums (not holding any inner type) without an associated enum
    ( $enumnameconfig:ident, { $( $(#[$serdemetas:meta]),* $enumattribute:ident as $strname:tt ),* $(,)? } ) => {
        #[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
        #[serde(tag = "type")]
        pub enum $enumnameconfig {
            $(
            #[serde(rename = $strname)]
            $(#[$serdemetas])*
            $enumattribute,
            )*
        }
    };
    // without an associated enum
    ( $enumnameconfig:ident, { $( $(#[$serdemetas:meta]),* $enumattribute:ident as $strname:tt : $configtypename:ty ),* $(,)? }  ) => {
        #[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
        #[serde(tag = "type")]
        pub enum $enumnameconfig {
            $(
            #[serde(rename = $strname)]
            $(#[$serdemetas])*
            $enumattribute($configtypename),
            )*
        }

        $(
            impl From<$configtypename> for $enumnameconfig {
                /// Create a new enum from a given configuration
                fn from(config: $configtypename) -> $enumnameconfig {
                    $enumnameconfig::$enumattribute(config)
                }
            }
        )*
    };
}

/// This allows a more intuitive 4x4 matrices deserialisation in scene files
pub fn from_rows<'de, D>(deserializer: D) -> Result<Matrix4f, D::Error>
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
/// a reflectance spectra which are then interpreted as constant textures
pub fn from_texture_or_reflectance_spectrum<'de, D>(
    deserializer: D,
) -> Result<TextureConfig, D::Error>
where
    D: Deserializer<'de>,
{
    // We can both parse a texture config or an array using this specialized deserializer
    struct TextureOrSpectrumConfig;

    impl<'de> Visitor<'de> for TextureOrSpectrumConfig {
        type Value = TextureConfig;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("spectrum or texture struct")
        }

        // Visitor for a sequence, implemented by algebra and allowing us to construct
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
                    value: SpectrumConfig::Reflectance { rgb },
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

    deserializer.deserialize_any(TextureOrSpectrumConfig)
}

/// This specialized deserializer can both handle generic TextureConfigs as well as
/// a illuminant spectra which are then interpreted as constant textures
pub fn from_texture_or_illuminant_spectrum<'de, D>(
    deserializer: D,
) -> Result<TextureConfig, D::Error>
where
    D: Deserializer<'de>,
{
    // We can both parse a texture config or an array using this specialized deserializer
    struct TextureOrSpectrumConfig;

    impl<'de> Visitor<'de> for TextureOrSpectrumConfig {
        type Value = TextureConfig;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("spectrum or texture struct")
        }

        // Visitor for a sequence, implemented by algebra and allowing us to construct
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
                    value: SpectrumConfig::Illuminant { rgb },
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

    deserializer.deserialize_any(TextureOrSpectrumConfig)
}

/// Deserialize from an array of 2 float or a single float
pub fn from_array2f_or_float<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Vector2f, D::Error> {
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
pub fn from_array3f_or_float<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Vector3f, D::Error> {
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
