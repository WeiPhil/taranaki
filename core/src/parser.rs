use crate::{
    emitters::{Emitter, EmitterConfig},
    film::Film,
    integrators::{Integrator, SamplingIntegratorConfig},
    samplers::SamplerConfig,
    scene::Scene,
    sensors::Sensor,
    sensors::SensorConfig,
    sensors::SensorPlugin,
    shapes::Shape,
    shapes::ShapeConfig,
    shapes::*,
};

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

impl TnkiParser {
    /**
     *  Loads a .tnki scene file and builds a new scene and associated film.
     *  During the parsing the working directory is temporarily set to the scene file
     *  for intuitive scene description.
     */
    pub fn load_scene(filename: &PathBuf) -> (Scene, Arc<Film>) {
        info!("Loading scene file {:?}..", filename.file_name().unwrap());

        let toml_string =
            fs::read_to_string(filename).expect("The specified scene file couldn't be loaded!");

        // Save the current working directory
        let current_working_dir = std::env::current_dir().unwrap();

        // Set the working directory to the scene filename
        std::env::set_current_dir(
            filename
                .parent()
                .expect("Scene filepath has no parent directory!"),
        )
        .expect("Could not set new working directory");

        let config: SceneConfig = toml::from_str(&toml_string).unwrap();

        debug!("{:#?}", config);

        let sensor: Sensor = config.sensor.into();

        let integrator = Integrator::Sampling(config.integrator.into());

        let sampler = config.sampler.into();

        let film = sensor.film();

        let mut scene = Scene::empty(sensor, integrator, sampler);

        // Parse all shapes and associated instances
        for shape_config in config.shape {
            let shapes_emitters = TnkiParser::parse_shape_config(shape_config);

            for (shape, optional_emitter) in shapes_emitters {
                scene.add_shape(shape);
                if let Some(emitter) = optional_emitter {
                    scene.add_emitter(emitter);
                }
            }
        }

        // Parse all emitters (which are not associated with a shape)
        if let Some(emitter_configs) = config.emitter {
            for emitter_config in emitter_configs {
                scene.add_emitter(Arc::new(emitter_config.into()));
            }
        }

        info!("Scene Loaded!");

        std::env::set_current_dir(current_working_dir)
            .expect("Could not set saved working directory");

        scene.init();

        (scene, film)
    }

    fn parse_shape_config(shape_config: ShapeConfig) -> Vec<(Arc<Shape>, Option<Arc<Emitter>>)> {
        macro_rules! parse_shapes_with_instances {
            ($($shapevariant:ident),+) => {
                {
                match shape_config {
                    $(ShapeConfig::$shapevariant(config) => {
                        let mut shape = Arc::new(Shape::$shapevariant($shapevariant::new( config.clone() )));

                        let mut emitter: Option<Arc<Emitter>> = None;
                        if let Some(emitter_config) = config.emitter {
                            match emitter_config {
                                EmitterConfig::Area(mut area_config) =>{
                                    area_config.shape = Arc::downgrade(&shape);
                                    let tmp_emitter: Arc<Emitter> = Arc::new(Emitter::Area(area_config.into()));
                                    let mut_shape;
                                    unsafe {
                                        mut_shape = Arc::get_mut_unchecked(&mut shape);
                                    }
                                    match mut_shape {
                                        Shape::$shapevariant(inner_shape) => {
                                            inner_shape.set_emitter(tmp_emitter.clone());
                                        }
                                        _ => panic!("Can't set any emitter for this shape variant")
                                    }

                                    // shape.assign_emitter();
                                    emitter = Some(tmp_emitter);
                                },
                                _ => panic!("Only area emitters can be assigned to shapes")
                            }
                        }

                        let mut shapes_emitters = Vec::new();
                        if let Some(configs) = config.instances {
                            for mut instance_config in configs {
                                instance_config.shape = Arc::downgrade(&shape);
                                shapes_emitters.push((
                                    Arc::new(Shape::Instance(instance_config.into())),
                                    emitter.as_ref().cloned(),
                                ))
                            }
                        }

                        // Add the main shape
                        shapes_emitters.push((shape, emitter));
                        shapes_emitters
                    }),+
                }
            }
            };
        }

        parse_shapes_with_instances!(TriangleMesh, Rectangle, Cube, Sphere, MovingSphere)
    }
}
