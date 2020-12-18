use crate::emitters::EmitterConfig;
use crate::integrators::SamplingIntegratorConfig;
use crate::samplers::SamplerConfig;
use crate::sensors::SensorConfig;
use crate::sensors::SensorPlugin;
use crate::{
    bsdfs::BsdfConfig,
    shapes::{Cube, Shape, Sphere, TriangleMesh},
    utils::transform::TransformSequenceConfig,
    utils::vector::Point3f,
};
use crate::{film::Film, scene::Scene};

use crate::{sensors::Sensor, utils::Float};
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf, sync::Arc};

pub struct TnkiParser;

#[derive(Deserialize, Serialize, Debug)]
struct SceneConfig {
    name: String,
    sampler: SamplerConfig,
    integrator: SamplingIntegratorConfig,
    sensor: SensorConfig,
    shape: Vec<ShapeConfig>,
    emitter: Option<Vec<EmitterConfig>>,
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
    pub fn load_scene(filename: &PathBuf) -> (Scene, Arc<Film>) {
        info!("Loading scene file {:?}..", filename.file_name().unwrap());

        let toml_string =
            fs::read_to_string(filename).expect("The specified scene file couldn't be loaded!");

        let config: SceneConfig = toml::from_str(&toml_string).unwrap();

        debug!("{:#?}", config);

        let sensor: Sensor = config.sensor.into();

        let integrator = config.integrator.into();

        let sampler = config.sampler.into();

        let film = sensor.film();

        let mut scene = Scene::empty(sensor, integrator, sampler);

        for shape_config in config.shape {
            for shape in TnkiParser::parse_shape_config(shape_config) {
                scene.add_shape(Arc::new(shape));
            }
        }

        if let Some(emitter_configs) = config.emitter {
            for emitter_config in emitter_configs {
                scene.add_emitter(Arc::new(emitter_config.into()));
            }
        }

        info!("Scene Loaded!");

        scene.init();

        (scene, film)
    }

    fn parse_shape_config(shape_config: ShapeConfig) -> Vec<Shape> {
        match shape_config {
            ShapeConfig::ObjMeshConfig(obj_mesh_config) => {
                let bsdf = obj_mesh_config.bsdf.into();

                let meshes =
                    TriangleMesh::load_from_obj(obj_mesh_config.filename.as_ref(), Arc::new(bsdf));

                meshes
                    .into_iter()
                    .map(|mesh| Shape::TriangleMesh(mesh))
                    .collect()
            }
            ShapeConfig::CubeConfig(cube_config) => {
                let bsdf = cube_config.bsdf.into();

                let cube = Shape::Cube(Cube::new(cube_config.min, cube_config.max, Arc::new(bsdf)));
                vec![cube]
            }
            ShapeConfig::SphereConfig(sphere_config) => {
                let bsdf = sphere_config.bsdf.into();

                let sphere = Shape::Sphere(Sphere::new(
                    sphere_config.center,
                    sphere_config.radius,
                    Arc::new(bsdf),
                ));
                vec![sphere]
            }
        }
    }
}
