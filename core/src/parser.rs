use crate::filters::RecFilterConfig;
use crate::sensors::{Perspective, Thinlens};
use crate::{
    bbox::Bbox2u,
    bsdfs::Bsdf,
    emitters::Emitter,
    integrators::{
        ao::AmbientOcclusionIntegrator, normal::NormalIntegrator, pathbsdf::PathBsdfIntegrator,
        simple::SimpleIntegrator, Integrator, SamplingIntegrator,
    },
    samplers::{Independent, Sampler},
    shapes::{Cube, Shape, Sphere, TriangleMesh},
    utils::{
        vector::{Color3f, Point3f},
        UInt,
    },
};
use crate::{bsdfs::BsdfConfig, utils::transform::TransformSequenceConfig};
use crate::{emitters::EmitterConfig, utils::transform::Transform3f};
use crate::{film::Film, scene::Scene};
use crate::{
    filters::RecFilter,
    utils::vector::{Point2u, Vector2u},
};
use crate::{sensors::Sensor, utils::Float};
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf, sync::Arc};

pub struct TnkiParser;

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
    to_world: TransformSequenceConfig,
    fov: Float,
}

#[derive(Deserialize, Serialize, Debug)]
struct ThinlensConfig {
    film: FilmConfig,
    filter: RecFilterConfig,
    to_world: TransformSequenceConfig,
    fov: Float,
    aperture: Float,
    focus_dist: Float,
    shutter_start: Float,
    shutter_end: Float,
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
struct SphereConfig {
    center: Point3f,
    radius: Float,
    bsdf: BsdfConfig,
    instances: Option<TransformSequenceConfig>,
}

#[derive(Deserialize, Serialize, Debug)]
struct ObjMeshConfig {
    filename: String,
    bsdf: BsdfConfig,
    instances: Option<TransformSequenceConfig>,
}
#[derive(Deserialize, Serialize, Debug)]
struct CubeConfig {
    min: Point3f,
    max: Point3f,
    bsdf: BsdfConfig,
    instance: Option<TransformSequenceConfig>,
}

impl TnkiParser {
    pub fn load_scene(filename: &PathBuf) -> (Scene, Film) {
        info!("Loading scene file {:?}..", filename.file_name().unwrap());

        let toml_string =
            fs::read_to_string(filename).expect("The specified scene file couldn't be loaded!");

        let config: SceneConfig = toml::from_str(&toml_string).unwrap();

        debug!("{:#?}", config);

        let film: Film;

        let sensor: Sensor;

        let rec_filter: RecFilter;

        match config.sensor {
            SensorConfig::Perspective(perspective) => {
                rec_filter = perspective.filter.into();

                film = Film::new(
                    Vector2u::new(perspective.film.height, perspective.film.width),
                    Some(Bbox2u::new(
                        Point2u::new(0, 0),
                        Point2u::new(perspective.film.height, perspective.film.width),
                    )),
                    rec_filter,
                    config.name,
                );

                let to_world = TnkiParser::parse_transform(perspective.to_world);

                sensor = Sensor::Perspective(Perspective::new(
                    to_world,
                    film.aspect_ratio,
                    perspective.fov,
                ));
            }
            SensorConfig::Thinlens(thinlens) => {
                rec_filter = thinlens.filter.into();

                film = Film::new(
                    Vector2u::new(thinlens.film.height, thinlens.film.width),
                    Some(Bbox2u::new(
                        Point2u::new(0, 0),
                        Point2u::new(thinlens.film.height, thinlens.film.width),
                    )),
                    rec_filter,
                    config.name,
                );

                let to_world = TnkiParser::parse_transform(thinlens.to_world);

                sensor = Sensor::Thinlens(Thinlens::new(
                    to_world,
                    film.aspect_ratio,
                    thinlens.fov,
                    thinlens.aperture,
                    thinlens.focus_dist,
                ));
            }
        }

        let integrator = TnkiParser::parse_integrator_config(config.integrator);

        let sampler = TnkiParser::parse_sampler_config(config.sampler);

        let mut scene = Scene::empty(sensor, integrator, sampler);

        for shape_config in config.shape {
            for shape in TnkiParser::parse_shape_config(shape_config) {
                scene.add_shape(Arc::new(shape));
            }
        }

        if let Some(emitter_configs) = config.emitter {
            for emitter_config in emitter_configs {
                scene.add_emitter(Arc::new(TnkiParser::parse_emitter_config(emitter_config)));
            }
        }

        info!("Scene Loaded!");

        scene.init();

        (scene, film)
    }

    fn parse_shape_config(shape_config: ShapeConfig) -> Vec<Shape> {
        match shape_config {
            ShapeConfig::ObjMeshConfig(obj_mesh_config) => {
                let bsdf = TnkiParser::parse_bsdf_config(obj_mesh_config.bsdf);

                let meshes =
                    TriangleMesh::load_from_obj(obj_mesh_config.filename.as_ref(), Arc::new(bsdf));

                meshes
                    .into_iter()
                    .map(|mesh| Shape::TriangleMesh(mesh))
                    .collect()
            }
            ShapeConfig::CubeConfig(cube_config) => {
                let bsdf = TnkiParser::parse_bsdf_config(cube_config.bsdf);

                let cube = Shape::Cube(Cube::new(cube_config.min, cube_config.max, Arc::new(bsdf)));
                vec![cube]
            }
            ShapeConfig::SphereConfig(sphere_config) => {
                let bsdf = TnkiParser::parse_bsdf_config(sphere_config.bsdf);

                let sphere = Shape::Sphere(Sphere::new(
                    sphere_config.center,
                    sphere_config.radius,
                    Arc::new(bsdf),
                ));
                vec![sphere]
            }
        }
    }

    fn parse_emitter_config(emitter_config: EmitterConfig) -> Emitter {
        emitter_config.into()
    }

    fn parse_sampler_config(sampler_config: SamplerConfig) -> Sampler {
        match sampler_config {
            SamplerConfig::Independent(sampler) => Sampler::Independent(Independent::new(
                sampler.seed.or(Some(0)).unwrap(),
                sampler.sample_count,
            )),
        }
    }

    fn parse_integrator_config(integrator_config: IntegratorConfig) -> Integrator {
        match integrator_config {
            IntegratorConfig::Ao(_) => Integrator::Sampling(SamplingIntegrator::AmbientOcclusion(
                AmbientOcclusionIntegrator::new(),
            )),
            IntegratorConfig::Simple(_) => {
                Integrator::Sampling(SamplingIntegrator::Simple(SimpleIntegrator::new()))
            }
            IntegratorConfig::Normal(_) => {
                Integrator::Sampling(SamplingIntegrator::Normal(NormalIntegrator::new()))
            }
            IntegratorConfig::PathBsdf(pathbsdf_config) => Integrator::Sampling(
                SamplingIntegrator::PathBsdf(PathBsdfIntegrator::new(pathbsdf_config.max_depth)),
            ),
        }
    }

    fn parse_bsdf_config(bsdf_config: BsdfConfig) -> Bsdf {
        bsdf_config.into()
    }

    fn parse_transform(transform_configs: TransformSequenceConfig) -> Transform3f {
        transform_configs.into()
    }
}
