use crate::{
    emitters::{Emitter, EmitterConfig},
    film::Film,
    integrators::{Integrator, SamplingIntegratorConfig},
    renderer::RenderConfiguration,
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
use std::{fs, path::Path, sync::Arc};

pub struct TnkiParser;

/// Structure used to parse a single scene
#[derive(Deserialize, Serialize, Debug)]
pub struct SceneConfig {
    name: String,
    sampler: SamplerConfig,
    integrator: SamplingIntegratorConfig,
    sensor: SensorConfig,
    shape: Vec<ShapeConfig>,
    emitter: Option<Vec<EmitterConfig>>,
}

/// Structure used to parse multiples scenes in a single file
#[derive(Deserialize, Serialize, Debug)]
pub struct MultiSceneConfig {
    scene: Vec<SceneConfig>,
}

impl TnkiParser {
    /// Loads a scene from a scene configuration files
    pub fn load_scene_from_config(config: SceneConfig) -> (Scene, Arc<Film>) {
        let sensor: Sensor = config.sensor.into();

        let integrator = Integrator::Sampling(config.integrator.into());

        let sampler = config.sampler.into();

        let film = sensor.film();

        let mut scene = Scene::new_empty(config.name, sensor, integrator, sampler);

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

        scene.init();

        (scene, film)
    }

    /**
     *  Loads a .tnki scene file and builds a new scene and associated film.
     *  During the parsing the working directory is temporarily set to the scene file
     *  for intuitive scene description.
     */
    pub fn load_scene(render_config: &RenderConfiguration) -> (Scene, Arc<Film>) {
        let filename = &render_config.scene_filename;
        info!("Loading scene from {:?}..", &filename);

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
        let scene_name = config.name.clone();

        let scene_film = TnkiParser::load_scene_from_config(config);

        // TODO: check that the film has a format that corresponds to the output filename to avoid
        // rendering when an incorrect combination is specified in advance.

        std::env::set_current_dir(current_working_dir)
            .expect("Could not set saved working directory");

        match scene_name.as_ref() {
            "" => info!("Scene loaded!"),
            name => info!("Scene loaded! ({})", name),
        }
        debug!("\n{:#?}", scene_film.0);

        scene_film
    }

    /**
     *  Loads a .tnki file describing multiple scenes.
     *  During the parsing the working directory is temporarily set to the scene file
     *  for intuitive scene description.
     */
    pub fn load_multi_scene(filename: &Path) -> Vec<(Scene, Arc<Film>)> {
        info!("Loading multiple scenes from {:?}..", &filename);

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

        let mut scenes = Vec::new();

        let multi_scene_config: MultiSceneConfig =
            toml::from_str(&toml_string).expect("Couldn't load multiples scenes. The file must describe an array of [[scene]] at the top level.");

        for config in multi_scene_config.scene {
            let scene_name = config.name.clone();
            let scene_film = TnkiParser::load_scene_from_config(config);

            match scene_name.as_ref() {
                "" => info!("Scene loaded!"),
                name => info!("Scene loaded! ({})", name),
            }

            scenes.push(scene_film);
        }

        std::env::set_current_dir(current_working_dir)
            .expect("Could not set saved working directory");

        scenes
    }

    fn parse_shape_config(shape_config: ShapeConfig) -> Vec<(Arc<Shape>, Option<Arc<Emitter>>)> {
        macro_rules! parse_shapes_with_instances {
            ($($shapevariant:ident),+) => {
                {
                match shape_config {
                    $(ShapeConfig::$shapevariant(config) => {
                        let mut shape = Arc::new(Shape::$shapevariant($shapevariant::new( config.clone() ).into()));

                        let mut emitter: Option<Arc<Emitter>> = None;
                        if let Some(emitter_config) = config.emitter {
                            match emitter_config {
                                EmitterConfig::Area(mut area_config) =>{
                                    area_config.shape = Arc::downgrade(&shape);
                                    let tmp_emitter: Arc<Emitter> = Arc::new(Emitter::Area(area_config.into()));
                                    let mut_shape = unsafe { Arc::get_mut_unchecked(&mut shape) };
                                    match mut_shape {
                                        Shape::$shapevariant(inner_shape) => {
                                            inner_shape.set_emitter(tmp_emitter.clone());
                                        }
                                        _ => panic!("Can't set any emitter for this shape variant")
                                    }

                                    // shape.assign_emitter();
                                    emitter = Some(tmp_emitter);
                                },
                                EmitterConfig::Collimated(mut collimated_config) =>{
                                    collimated_config.shape = Arc::downgrade(&shape);
                                    let tmp_emitter: Arc<Emitter> = Arc::new(Emitter::Collimated(collimated_config.into()));
                                    let mut_shape = unsafe { Arc::get_mut_unchecked(&mut shape) };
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

        parse_shapes_with_instances!(TriangleMesh, Rectangle, Cube, Sphere)
    }
}
