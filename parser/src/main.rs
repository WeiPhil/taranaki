extern crate nalgebra as na;
extern crate serde;
extern crate toml;

use na::{Matrix4, Point3, Vector3, Vector4};
use serde::Deserializer;
use serde::{de::value::StringDeserializer, Deserialize, Serialize};
use std::fs;

type Vector3f = Vector3<f32>;
type Point3f = Point3<f32>;
type Color3f = Vector3f;
type Vector4f = Vector4<f32>;
type Matrix4f = Matrix4<f32>;

#[derive(Deserialize, Serialize, Debug)]
struct SamplerPluginConfig {
    name: String,
    spp: u32,
}

#[derive(Deserialize, Serialize, Debug)]
struct FilmConfig {
    height: u32,
    width: u32,
}

#[derive(Deserialize, Serialize, Debug)]
struct SceneConfig {
    name: String,
    sampler: SamplerPluginConfig,
    integrator: IntegratorConfig,
    sensor: SensorConfig,
    shape: Vec<Shapes>,
}

#[derive(Deserialize, Serialize, Debug)]
struct IntegratorConfig {
    name: String,
}

fn from_row_vectors<'de, D>(deserializer: D) -> Result<Matrix4f, D::Error>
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
struct SensorConfig {
    film: FilmConfig,
    filter: Option<FilterConfig>,
    to_world: Vec<Transforms>,
    #[serde(skip)]
    fov: f32,
}

// #[serde(default = "path_to_function")]

#[derive(Deserialize, Serialize, Debug)]
struct FilterConfig {
    name: String,
    radius: f32,
}

#[derive(Deserialize, Serialize, Debug)]
#[serde(tag = "type")]
enum Bsdf {
    #[serde(rename = "diffuse")]
    Diffuse(Diffuse),
    #[serde(rename = "dielectric")]
    Dieletric(Dielectric),
}

#[derive(Deserialize, Serialize, Debug)]
#[serde(tag = "type")]
enum Shapes {
    #[serde(rename = "sphere")]
    Sphere(Sphere),
    #[serde(rename = "cube")]
    Cube(Cube),
}

#[derive(Deserialize, Serialize, Debug)]
enum Transforms {
    #[serde(rename = "matrix")]
    #[serde(deserialize_with = "from_row_vectors")]
    Matrix(Matrix4f),
    #[serde(rename = "scale")]
    Scale(Vector3f),
    #[serde(rename = "translate")]
    Translate(Vector3f),
    #[serde(rename = "lookat")]
    Lookat(Lookat),
}

#[derive(Deserialize, Serialize, Debug)]
struct Lookat {
    origin: Point3f,
    target: Point3f,
    up: Vector3f,
}

#[derive(Deserialize, Serialize, Debug)]
struct Sphere {
    position: Color3f,
    // bsdf: Bsdf,
}
#[derive(Deserialize, Serialize, Debug)]
struct Cube {
    albedo: Color3f,
    bsdf: Bsdf,
    instance: Vec<Transforms>,
}

#[derive(Deserialize, Serialize, Debug)]
struct Diffuse {
    albedo: Color3f,
}
#[derive(Deserialize, Serialize, Debug)]
struct Dielectric {
    ior: f32,
}

// gen_params_for!(BsdfPlugin,"diffuse",DiffuseStruct);

fn main() {
    let filename = "../test_scene.tnki";
    let toml_string = fs::read_to_string(filename).unwrap();

    let config: SceneConfig = toml::from_str(&toml_string).unwrap();

    println!("{:#?}", config);

    // println!("{:#?}", config.sensor.to_world)
}
