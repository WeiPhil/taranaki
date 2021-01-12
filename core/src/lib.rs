#![feature(get_mut_unchecked)]

#[macro_use]
extern crate smallvec;
extern crate exr;
extern crate image;
#[macro_use]
extern crate log;
extern crate nalgebra as na;
#[macro_use]
extern crate paste;
extern crate rand;
extern crate rand_pcg;
extern crate rayon;
extern crate serde;
extern crate spin;
extern crate superslice;
extern crate tobj;
extern crate toml;

pub mod bbox;
pub mod bsdfs;
pub mod bvh;
pub mod config;
pub mod emitters;
pub mod film;
pub mod filters;
pub mod integrators;
pub mod lighthierarchy;
pub mod mediums;
pub mod parser;
pub mod phases;
pub mod ray;
pub mod renderer;
pub mod samplers;
pub mod scene;
pub mod sensors;
pub mod shapes;
pub mod textures;
#[macro_use]
pub mod utils;

// use super::{transform::Matrix4f, vector::Vector4f};
// use crate::textures::ConstantTextureConfig;
// use crate::textures::TextureConfig;
// use crate::utils::vector::Color3f;
// use serde::de::MapAccess;
// use serde::de::SeqAccess;
// use serde::de::Visitor;
// use serde::{Deserialize, Deserializer};

// trace_macros!(true);

// /// TODO: nice explanation, examples
// #[macro_export]
// macro_rules! gen_struct_config {
//     // General case
//     ( $configstructname:ident for $structname:ident,  { $( $param:ident : $(optional_typename:ty as Option ),* $($typename:ty ),* = $defaultvalue:expr $(=> $deserializename:tt),*),* $(,)? }  ) => {

//         #[derive(serde::Deserialize, serde::Serialize, Debug)]
//         pub struct $configstructname {
//             $(
//             $(#[serde(deserialize_with = $deserializename)])*
//             pub $param: $( $typename )* $(Option<$optional_typename>)* ,
//             )*
//         }

//         impl Default for $configstructname {
//             fn default() -> Self {
//                 $configstructname {
//                     $($param: $defaultvalue,)*
//                 }
//              }
//         }

//         impl From<$configstructname> for $structname {
//             /// Create a new struct from a given configuration
//             fn from(config: $configstructname) -> $structname {
//                 $structname::new(
//                     $(
//                         $( config.$param.map(|inner : $optional_typename| inner.into()) ),*
//                         $( From::<$typename>::from(config.$param) ),*
//                     ,)*
//                 )
//             }
//         }
//     };
//     // Anonymous struct
//     ( $configstructname:ident for $structname:ident,  { $typename:ty = $defaultvalue:expr $(=> $deserializename:tt),* }  ) => {
//         #[derive(serde::Deserialize, serde::Serialize, Debug)]
//         pub struct $configstructname($(#[serde(deserialize_with = $deserializename)]),* $typename);

//         impl Default for $configstructname {
//             fn default() -> Self {
//                 $configstructname( $defaultvalue)
//             }
//         }

//         impl From<$configstructname> for $structname {
//             /// Create a new struct from a given configuration
//             fn from(config: $configstructname) -> $structname {
//                 $structname(config.0.into())
//             }
//         }

//     };
//     // Struct without any member
//     ( $configstructname:ident for $structname:ident) => {
//         #[derive(serde::Deserialize, serde::Serialize, Debug)]
//         pub struct $configstructname;

//         impl Default for $configstructname {
//             fn default() -> Self {
//                 $configstructname {}
//             }
//         }

//         impl From<$configstructname> for $structname {
//             /// Create a new struct from a given configuration
//             fn from(_config: $configstructname) -> $structname {
//                 $structname {}
//             }
//         }

//     };
//     // Implementation macros
//     // most specific (option)
//     (impl $param:ident , Option<$optional_typename:ty>) => {
//         config.$param.map(|inner| inner.into())
//     };
//     // least specific (generic)
//     (impl $param:ident , typename:ty) => {
//         config.$param.map(|inner| inner.into())
//     };

// }

// trace_macros!(false);

// /// TODO: nice explanation, examples
// #[macro_export]
// macro_rules! gen_enum_config {
//     ( $enumnameconfig:ident for $enumname:ident, { $($enumattribute:ident as $strname:tt : $typename:ty $(=> $deserializename:tt),*),* $(,)? }  ) => {
//         #[derive(serde::Deserialize, serde::Serialize, Debug)]
//         #[serde(tag = "type")]
//         pub enum $enumnameconfig {
//             $(
//             #[serde(rename = $strname)]
//             $(#[serde(deserialize_with = $deserializename)])*
//             $enumattribute($typename),
//             )*
//         }

//         impl From<$enumnameconfig> for $enumname {
//             /// Create a new enum from a given configuration
//             fn from(config: $enumnameconfig) -> $enumname {
//                 match config{
//                     $($enumnameconfig::$enumattribute(enum_config) => $enumname::$enumattribute(<$typename>::from(enum_config).into()) ,)*
//                 }
//             }
//         }
//     };
// }

// /// This allows a more intuitive 4x4 matrices deserialisation in scene files
// pub fn from_row_vectors<'de, D>(deserializer: D) -> Result<Matrix4f, D::Error>
// where
//     D: Deserializer<'de>,
// {
//     let s: [Vector4f; 4] = Deserialize::deserialize(deserializer)?;
//     // do better hex decoding than this
//     Ok(Matrix4f::from_rows(&[
//         s[0].transpose(),
//         s[1].transpose(),
//         s[2].transpose(),
//         s[3].transpose(),
//     ]))
// }

// /// This specialized deserializer can both handle generic TextureConfigs as well as
// /// Vector3f which are then interpreted as constant textures
// pub fn from_texture_or_array<'de, D>(deserializer: D) -> Result<TextureConfig, D::Error>
// where
//     // T: Deserialize<'de>, //+ FromStr<Err = Void>,
//     D: Deserializer<'de>,
// {
//     // We can both parse a texture config or an array using this specialized deserializer
//     struct TextureOrArray;

//     impl<'de> Visitor<'de> for TextureOrArray {
//         type Value = TextureConfig;

//         fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
//             formatter.write_str("array or texture struct")
//         }

//         // Visitor for a sequence, implemented by algebra and allowing us to construct
//         // the desired ConstantTextureConfig from an array
//         fn visit_seq<A>(self, seq: A) -> Result<TextureConfig, A::Error>
//         where
//             A: SeqAccess<'de>,
//         {
//             let res: Result<Color3f, A::Error> =
//                 Deserialize::deserialize(serde::de::value::SeqAccessDeserializer::new(seq));

//             match res {
//                 Err(err) => Err(err),
//                 Ok(vector) => Ok(TextureConfig::Constant(ConstantTextureConfig {
//                     color: vector,
//                 })),
//             }
//         }

//         // Visitor for a classic struct
//         fn visit_map<M>(self, map: M) -> Result<TextureConfig, M::Error>
//         where
//             M: MapAccess<'de>,
//         {
//             Deserialize::deserialize(serde::de::value::MapAccessDeserializer::new(map))
//         }
//     }

//     deserializer.deserialize_any(TextureOrArray)
// }
