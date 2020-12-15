use super::vector::{Matrix4f, Vector4f};
use crate::textures::ConstantTextureConfig;
use crate::textures::TextureConfig;
use crate::utils::vector::Color3f;
use serde::de::MapAccess;
use serde::de::SeqAccess;
use serde::de::Visitor;
use serde::{Deserialize, Deserializer};

/// TODO: nice explanation, examples
#[macro_export]
macro_rules! gen_struct_config {
    ( $structname:ident ,  { $( $param:ident : $typename:ty = $defaultvalue:expr $(=> $deserializename:tt),*),* $(,)? }  ) => {
        #[derive(serde::Deserialize, serde::Serialize, Debug)]
        pub struct $structname {
            $(
            $(#[serde(deserialize_with = $deserializename)])*
            pub $param: $typename,
            )*
        }

        impl Default for $structname {
            fn default() -> Self {
                $structname {
                    $($param: $defaultvalue,)*
                }
             }
        }

    };
    // Struct without any member
    ( $structname:ident ) => {
        #[derive(serde::Deserialize, serde::Serialize, Debug)]
        pub struct $structname;

        impl Default for $structname {
            fn default() -> Self {
                $structname {}
             }
        }

    };
}

/// TODO: nice explanation, examples
#[macro_export]
macro_rules! gen_enum_config {
    ( $enumname:ident , { $($enumattribute:ident as $strname:tt : $typename:ty $(=> $deserializename:tt),*),* $(,)? }  ) => {
        #[derive(serde::Deserialize, serde::Serialize, Debug)]
        #[serde(tag = "type")]
        pub enum $enumname {
            $(
            #[serde(rename = $strname)]
            $(#[serde(deserialize_with = $deserializename)])*
            $enumattribute($typename),
            )*
        }
    };
}

/// This allows a more intuitive 4x4 matrices deserialisation in scene files
pub fn from_row_vectors<'de, D>(deserializer: D) -> Result<Matrix4f, D::Error>
where
    D: Deserializer<'de>,
{
    let s: [Vector4f; 4] = Deserialize::deserialize(deserializer)?;
    // do better hex decoding than this
    Ok(Matrix4f::from_rows(&[
        s[0].transpose(),
        s[1].transpose(),
        s[2].transpose(),
        s[3].transpose(),
    ]))
}

/// This specialized deserializer can both handle generic TextureConfigs as well as
/// Vector3f which are then interpreted as constant textures
pub fn from_texture_or_array<'de, D>(deserializer: D) -> Result<TextureConfig, D::Error>
where
    // T: Deserialize<'de>, //+ FromStr<Err = Void>,
    D: Deserializer<'de>,
{
    // We can both parse a texture config or an array using this specialized deserializer
    struct TextureOrArray;

    impl<'de> Visitor<'de> for TextureOrArray {
        type Value = TextureConfig;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("array or texture struct")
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
                Ok(vector) => Ok(TextureConfig::Constant(ConstantTextureConfig {
                    color: vector,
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

    deserializer.deserialize_any(TextureOrArray)
}
