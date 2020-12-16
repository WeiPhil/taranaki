#![feature(trace_macros)]

extern crate nalgebra as na;
extern crate serde;
extern crate toml;

use na::{Matrix4, Point3, Vector3, Vector4};
use paste::paste;
use serde::Deserializer;
use serde::{de::value::StringDeserializer, Deserialize, Serialize};
use std::{fs, path::PathBuf};

type Vector3f = Vector3<f32>;
type Point3f = Point3<f32>;
type Color3f = Vector3f;
type Vector4f = Vector4<f32>;
type Matrix4f = Matrix4<f32>;
type Float = f32;
type UInt = u32;

#[derive(Deserialize, Serialize, Debug)]
struct FilmConfig {
    height: UInt,
    width: UInt,
}

#[derive(Deserialize, Serialize, Debug)]
struct SceneConfig {
    name: String,
    sampler: SamplerConfig,
    integrator: IntegratorConfig,
    sensor: SensorConfig,
    shape: Vec<ShapeConfig>,
    emitter: Option<Vec<EmitterConfig>>,
}

#[derive(Deserialize, Serialize, Debug)]
#[serde(tag = "type")]
enum SamplerConfig {
    #[serde(rename = "independent")]
    Independent(IndependentConfig),
}

#[derive(Deserialize, Serialize, Debug)]
struct IndependentConfig {
    sample_count: UInt,
    seed: Option<u64>,
}

#[derive(Deserialize, Serialize, Debug)]
#[serde(tag = "type")]
enum IntegratorConfig {
    #[serde(rename = "ao")]
    Ao(AoConfig),
    #[serde(rename = "simple")]
    Simple(SimpleConfig),
    #[serde(rename = "normal")]
    Normal(NormalConfig),
    #[serde(rename = "path_bsdf")]
    PathBsdf(PathBsdfConfig),
}

#[derive(Deserialize, Serialize, Debug)]
struct AoConfig;

#[derive(Deserialize, Serialize, Debug)]
struct SimpleConfig;

#[derive(Deserialize, Serialize, Debug)]
struct NormalConfig;

#[derive(Deserialize, Serialize, Debug)]
struct PathBsdfConfig {
    #[serde(default = "max_depth_default")]
    max_depth: UInt,
}

fn max_depth_default() -> UInt {
    5
}

#[derive(Deserialize, Serialize, Debug)]
#[serde(tag = "type")]
enum SensorConfig {
    #[serde(rename = "perspective")]
    Perspective(PerspectiveConfig),
    #[serde(rename = "thinlens")]
    Thinlens(ThinlensConfig),
}

#[derive(Deserialize, Serialize, Debug)]
struct PerspectiveConfig {
    film: FilmConfig,
    filter: RecFilterConfig,
    to_world: Vec<TransformConfig>,
    fov: Float,
}

#[derive(Deserialize, Serialize, Debug)]
struct ThinlensConfig {
    film: FilmConfig,
    filter: RecFilterConfig,
    to_world: Vec<TransformConfig>,
    fov: Float,
    aperture: Float,
    focus_dist: Float,
    shutter_start: Float,
    shutter_end: Float,
}

// #[serde(default = "path_to_function")]

#[derive(Deserialize, Serialize, Debug)]
#[serde(tag = "type")]
enum RecFilterConfig {
    #[serde(rename = "gaussian")]
    Gaussian(GaussianConfig),
    #[serde(rename = "mean")]
    Mean(MeanConfig),
}

#[derive(Deserialize, Serialize, Debug)]
struct GaussianConfig {
    radius: Float,
    std_dev: Float,
}

#[derive(Deserialize, Serialize, Debug)]
struct MeanConfig {
    radius: Float,
}

#[derive(Deserialize, Serialize, Debug)]
enum TextureConfig {
    #[serde(rename = "bitmap")]
    Bitmap(String),
    #[serde(rename = "constant")]
    Constant(Color3f),
}

#[derive(Deserialize, Serialize, Debug)]
#[serde(tag = "type")]
enum ShapeConfig {
    #[serde(rename = "sphere")]
    SphereConfig(SphereConfig),
    #[serde(rename = "cube")]
    CubeConfig(CubeConfig),
    #[serde(rename = "obj")]
    ObjMeshConfig(ObjMeshConfig),
}

#[derive(Deserialize, Serialize, Debug)]
#[serde(tag = "type")]
enum EmitterConfig {
    #[serde(rename = "area")]
    Area(AreaConfig),
    #[serde(rename = "point")]
    Point(PointConfig),
    #[serde(rename = "constant")]
    ConstantConfig(ConstantConfig),
}

#[derive(Deserialize, Serialize, Debug)]
struct AreaConfig {
    radiance: Color3f,
}

#[derive(Deserialize, Serialize, Debug)]
struct PointConfig {
    intensity: Color3f,
    position: Point3f,
}

#[derive(Deserialize, Serialize, Debug)]
struct ConstantConfig {
    radiance: Color3f,
}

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

#[derive(Deserialize, Serialize, Debug)]
struct Lookat {
    origin: Point3f,
    target: Point3f,
    up: Vector3f,
}

#[derive(Deserialize, Serialize, Debug)]
struct SphereConfig {
    center: Point3f,
    radius: Float,
    bsdf: BsdfConfig,
    instances: Option<Vec<TransformConfig>>,
}

#[derive(Deserialize, Serialize, Debug)]
struct ObjMeshConfig {
    filename: String,
    bsdf: BsdfConfig,
    instances: Option<Vec<TransformConfig>>,
}
#[derive(Deserialize, Serialize, Debug)]
struct CubeConfig {
    min: Point3f,
    max: Point3f,
    bsdf: BsdfConfig,
    instance: Option<Vec<TransformConfig>>,
}

// trace_macros!(true);

#[macro_export]
macro_rules! gen_struct_config {
    ( $structname:ident ,  { $( $param:ident : $typename:ty = $defaultvalue:expr ),* }  ) => {
        #[derive(Deserialize, Serialize, Debug)]
        struct $structname {
            $($param: $typename,)*
        }

        impl Default for $structname {
            fn default() -> Self {
                $structname {
                    $($param: $defaultvalue,)*
                }
             }
        }

    };
}

gen_struct_config!(DiffuseConfig, {
    albedo: TextureConfig = TextureConfig::Constant(Color3f::new(0.0,0.0,0.0)),
    param1: Float = 0.1,
    param2: TextureConfig = TextureConfig::Constant(Color3f::new(0.0,0.0,0.0)),
    param3: Option<Float> = None}
);

// #[derive(Deserialize, Serialize, Debug)]
// struct DiffuseConfig {
//     albedo : TextureConfig,
//     param1: Float,
//     param2: TextureConfig,
//     param3: Option<Float>
// }

// impl Default for DiffuseConfig {
//     fn default() -> Self {
//         DiffuseConfig {
//             albedo: TextureConfig::Constant(Color3f::new(0.0,0.0,0.0)),
//             param1: 0.1,
//             param2: TextureConfig::Constant(Color3f::new(0.0,0.0,0.0)),
//             param3: None
//         }
//      }
// }

#[macro_export]
macro_rules! gen_enum_config {
    ( $enumname:ident , { $($enumattribute:ident as $strname:tt : $typename:ty $(| $deserializename:tt),*),* }  ) => {
        #[derive(Deserialize, Serialize, Debug)]
        enum $enumname {
            $(
            #[serde(rename = $strname)]
            $(#[serde(deserialize_with = $deserializename)])*
            $enumattribute($typename),
            )*
        }
    };
}

gen_enum_config!(TransformConfig, {
    Matrix as "matrix" : Matrix4f | "from_row_vectors",
    Scale as "scale" : Vector3f ,
    Translate as "scale" : Vector3f ,
    Lookat as "lookat" : Lookat
});

// #[derive(Deserialize, Serialize, Debug)]
// enum TransformConfig {
//     #[serde(rename = "matrix")]
//     #[serde(deserialize_with = "from_row_vectors")]
//     Matrix(Matrix4f),
//     #[serde(rename = "scale")]
//     Scale(Vector3f),
//     #[serde(rename = "translate")]
//     Translate(Vector3f),
//     #[serde(rename = "lookat")]
//     Lookat(Lookat),
// }

trace_macros!(false);

#[derive(Deserialize, Serialize, Debug)]
#[serde(tag = "type")]
enum BsdfConfig {
    #[serde(rename = "diffuse")]
    Diffuse(DiffuseConfig),
    #[serde(rename = "dielectric")]
    Dielectric(DielectricConfig),
}

// #[derive(Deserialize, Serialize, Debug)]
// struct DiffuseConfig {
//     albedo: TextureConfig,
// }
#[derive(Deserialize, Serialize, Debug)]
struct DielectricConfig {
    eta: f32,
}

enum Bsdf {
    Dielectric(Dielectric),
    Diffuse(Diffuse),
    // RoughMirror(RoughMirror),
    // PhaseFunction(PhaseFunction),
    // Null(Null),
}

struct Diffuse {
    albedo: UInt,
    param2: Color3f,
    param3: Float,
}

struct Dielectric {
    param1: UInt,
    param2: Color3f,
    param3: Float,
}

// #[derive(Deserialize, Serialize, Debug)]
// #[serde(tag = "type")]
// enum BsdfConfig {
//     #[serde(rename = "diffuse")]
//     Diffuse(DiffuseConfig),
//     #[serde(rename = "dielectric")]
//     Dielectric(DielectricConfig),
// }

fn main() {
    // let filename = PathBuf::from("../data/scenes/ajax_ao.tnki");
    // let toml_string = fs::read_to_string(filename).unwrap();

    // let config: SceneConfig = toml::from_str(&toml_string).unwrap();

    // println!("{:#?}", config);

    let a = Matrix4f::identity();

    let t: DiffuseConfig = DiffuseConfig::default();

    println!("{:#?}", a)
}
