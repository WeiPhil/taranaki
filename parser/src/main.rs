extern crate nalgebra as na;
extern crate serde;
extern crate toml;

use na::{Matrix4, Vector3, Vector4};
use serde::{de::value::StringDeserializer, Deserialize, Serialize};
use std::fs;

type Color3f = Vector3<f32>;
type Vector4f = Vector4<f32>;
// type Matrix4f = Matrix4<f32>;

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

#[derive(Deserialize, Serialize, Debug)]
struct SensorConfig {
    name: String,
    film: FilmConfig,
    filter: Option<FilterConfig>,
    transform: [Vector4f; 4],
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
struct BsdfPluginProperties {
    name: String,
    albedo: Color3f,
}

#[derive(Deserialize, Serialize, Debug)]
struct SphereShapePlugin {
    name: String,
    bsdf: BsdfPluginProperties,
}
#[derive(Deserialize, Serialize, Debug)]
#[serde(tag = "type")]
enum Shapes {
    Sphere(Sphere),
    Cube(Cube),
}
#[derive(Deserialize, Serialize, Debug)]
struct Sphere {
    name: String,
    albedo: Color3f,
}
#[derive(Deserialize, Serialize, Debug)]
struct Cube {
    name: String,
    albedo: Color3f,
}

// gen_params_for!(BsdfPlugin,"diffuse",DiffuseStruct);

fn main() {
    let filename = "../test_scene.tnki";
    let toml_string = fs::read_to_string(filename).unwrap();

    let config: SceneConfig = toml::from_str(&toml_string).unwrap();

    println!("{:#?}", config);
}
