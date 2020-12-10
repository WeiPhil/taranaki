use crate::{
    bbox::Bbox2u,
    filters::mean::Mean,
    integrators::{
        ao::AmbientOcclusionIntegrator, simple::SimpleIntegrator, Integrator, SamplingIntegrator,
    },
    shapes::TriangleMesh,
    utils::{
        parsing::*,
        vector::{Color3f, Matrix4f, Point3f, Vector3f},
    },
};
use crate::{film::Film, scene::Scene};
use crate::{
    filters::{gaussian::Gaussian, RecFilter},
    textures::Texture,
    utils::vector::{Point2u, Vector2u},
};
use crate::{sensors::Sensor, utils::Float};
use crate::{
    sensors::{Perspective, Thinlens},
    utils::vector::Transform3f,
};
use na::{Matrix4, Point3, Vector3, Vector4};
use serde::Deserializer;
use serde::{de::value::StringDeserializer, Deserialize, Serialize};
use std::fs;

pub struct TnkiParser;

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
    shape: Vec<ShapeConfig>,
}

#[derive(Deserialize, Serialize, Debug)]
#[serde(tag = "type")]
enum IntegratorConfig {
    #[serde(rename = "ao")]
    Ao(AoConfig),
    #[serde(rename = "simple")]
    Simple(SimpleConfig),
}

#[derive(Deserialize, Serialize, Debug)]
struct AoConfig;

#[derive(Deserialize, Serialize, Debug)]
struct SimpleConfig;

#[derive(Deserialize, Serialize, Debug)]
#[serde(tag = "type")]
enum SensorConfig {
    #[serde(rename = "ao")]
    Perspective(PerspectiveConfig),
    #[serde(rename = "simple")]
    Thinlense(ThinlenseConfig),
}

#[derive(Deserialize, Serialize, Debug)]
struct PerspectiveConfig {
    film: FilmConfig,
    filter: RecFilterConfig,
    to_world: Vec<Transforms>,
    fov: Float,
}

#[derive(Deserialize, Serialize, Debug)]
struct ThinlenseConfig {
    film: FilmConfig,
    filter: RecFilterConfig,
    to_world: Vec<Transforms>,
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
#[serde(tag = "type")]
enum BsdfConfig {
    #[serde(rename = "diffuse")]
    Diffuse(DiffuseConfig),
    #[serde(rename = "dielectric")]
    Dieletric(DielectricConfig),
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
    #[serde(rename = "wavefront_obj")]
    TriangleMeshConfig(TriangleMeshConfig),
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
    eye: Point3f,
    target: Point3f,
    up: Vector3f,
}

#[derive(Deserialize, Serialize, Debug)]
struct SphereConfig {
    center: Point3f,
    radius: Float,
    bsdf: BsdfConfig,
    instances: Vec<Transforms>,
}

#[derive(Deserialize, Serialize, Debug)]
struct TriangleMeshConfig {
    filename: String,
    bsdf: BsdfConfig,
    instances: Vec<Transforms>,
}
#[derive(Deserialize, Serialize, Debug)]
struct CubeConfig {
    bsdf: BsdfConfig,
    instance: Vec<Transforms>,
}

#[derive(Deserialize, Serialize, Debug)]
struct DiffuseConfig {
    albedo: TextureConfig,
}
#[derive(Deserialize, Serialize, Debug)]
struct DielectricConfig {
    ior: Float,
}

impl TnkiParser {
    pub fn load_scene(filename: String) -> (Scene, Film) {
        let toml_string = fs::read_to_string(filename).unwrap();

        let config: SceneConfig = toml::from_str(&toml_string).unwrap();

        let film_dim: Vector2u;

        let film: Film;

        let sensor: Sensor;

        let rec_filter: RecFilter;

        match config.sensor {
            SensorConfig::Perspective(perspective) => {
                match perspective.filter {
                    RecFilterConfig::Gaussian(_) => {
                        rec_filter = RecFilter::Gaussian(Gaussian::default())
                    }
                    RecFilterConfig::Mean(_) => rec_filter = RecFilter::Mean(Mean::default()),
                }

                film = Film::new(
                    Vector2u::new(perspective.film.height, perspective.film.width),
                    Some(Bbox2u::new(
                        Point2u::new(0, 0),
                        Point2u::new(perspective.film.height, perspective.film.width),
                    )),
                    rec_filter,
                    config.name,
                );

                let to_world = match perspective.to_world.first().unwrap() {
                    Transforms::Lookat(lookat) => Transform3f::from_matrix_unchecked(
                        Matrix4f::look_at_rh(&lookat.eye, &lookat.target, &lookat.up),
                    ),
                    _ => panic!("Not supported yet"),
                };

                sensor = Sensor::Perspective(Perspective::new(&film, to_world, perspective.fov));
            }
            SensorConfig::Thinlense(thinlens) => {
                match thinlens.filter {
                    RecFilterConfig::Gaussian(_) => {
                        rec_filter = RecFilter::Gaussian(Gaussian::default())
                    }
                    RecFilterConfig::Mean(_) => rec_filter = RecFilter::Mean(Mean::default()),
                }

                film = Film::new(
                    Vector2u::new(thinlens.film.height, thinlens.film.width),
                    Some(Bbox2u::new(
                        Point2u::new(0, 0),
                        Point2u::new(thinlens.film.height, thinlens.film.width),
                    )),
                    rec_filter,
                    config.name,
                );

                let to_world = match thinlens.to_world.first().unwrap() {
                    Transforms::Lookat(lookat) => Transform3f::from_matrix_unchecked(
                        Matrix4f::look_at_rh(&lookat.eye, &lookat.target, &lookat.up),
                    ),
                    _ => panic!("Not supported yet"),
                };

                sensor = Sensor::Thinlens(Thinlens::new(
                    &film,
                    to_world,
                    thinlens.fov,
                    thinlens.aperture,
                    thinlens.focus_dist,
                ));
            }
        }

        let integrator;

        match config.integrator {
            IntegratorConfig::Ao(_) => {
                integrator = Integrator::Sampling(SamplingIntegrator::AmbientOcclusion(
                    AmbientOcclusionIntegrator::new(),
                ))
            }
            IntegratorConfig::Simple(_) => {
                integrator =
                    Integrator::Sampling(SamplingIntegrator::Simple(SimpleIntegrator::new()))
            }
        }

        for shape in config.shape {}

        let scene = Scene::empty(sensor, integrator);

        (scene, film)
    }
}
