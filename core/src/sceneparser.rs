use std::{env, fs, path::PathBuf, sync::Once};

use crate::{
    emitters::{Emitter, EmitterConfig},
    scene::{EmitterKey, EmitterSlab, MultiSceneConfig, Scene, SceneConfig, ShapeKey, ShapeSlab},
    shapes::ShapeConfig,
    shapes::{Shape, ShapeInterface},
};

pub struct SceneParser;

static mut WORKING_DIR: Option<PathBuf> = None;
static INIT_WORKING_DIR: Once = Once::new();

/// The first call to this function will correctly set a static working directory
/// for all threads to work with consistently and avoid collisions when loading
/// multiple scenes simultaneously.
/// This assumes the working directory doesn't change during runtime.
pub fn static_working_dir() -> Option<PathBuf> {
    unsafe {
        INIT_WORKING_DIR.call_once(|| {
            WORKING_DIR = std::env::current_dir().ok();
        });
        WORKING_DIR.clone()
    }
}

impl SceneParser {
    /**
     *  Parses a .tnki scene file and builds a new scene and associated film.
     *  During the parsing the working directory is temporarily set to the scene file
     *  for intuitive scene description.
     */
    pub fn parse_scene_from_file(filename: PathBuf) -> (Scene, SceneConfig) {
        info!("Loading scene from {:}..", filename.display());

        let toml_string =
            fs::read_to_string(&filename).expect("The specified scene file couldn't be loaded!");

        // This is a (dirty) safety measure to ensure we never parse a scene config from two different directories
        // It essentially emulates a mutex on the set_current_dir function call
        if env::current_dir().unwrap() != static_working_dir().unwrap() {
            warn!("Waiting for another scene to be loaded to avoid path collision");
            while env::current_dir().unwrap() != static_working_dir().unwrap() {}
        }

        // Set the working directory to the scene filename
        env::set_current_dir(
            filename
                .parent()
                .expect("Scene filepath has no parent directory!"),
        )
        .expect("Could not set new working directory");

        let mut scene_config: SceneConfig = toml::from_str(&toml_string).unwrap();
        // Set filename of the scene that created this config
        scene_config.filename = filename;

        let scene = Scene::new(&mut scene_config);
        // TODO: check that the film has a format that corresponds to the output filename to avoid
        // rendering when an incorrect combination is specified in advance.

        env::set_current_dir(static_working_dir().unwrap())
            .expect("Could not set saved working directory");

        match scene_config.name.as_ref() {
            "" => info!("Scene loaded!"),
            name => info!("Scene loaded! ({})", name),
        }
        debug!("\n{:#?}", scene);

        (scene, scene_config)
    }

    /**
     *  Loads a .tnki file describing multiple scenes.
     *  During the parsing the working directory is temporarily set to the scene file
     *  for intuitive scene description.
     */
    pub fn parse_multi_scene_from_file(filename: PathBuf) -> Vec<Scene> {
        info!("Loading multiple scenes from {:}..", filename.display());

        let toml_string =
            fs::read_to_string(&filename).expect("The specified scene file couldn't be loaded!");

        // This is a (dirty) safety measure to ensure we never parse a scene config from two different directories
        if env::current_dir().unwrap() != static_working_dir().unwrap() {
            warn!("Waiting for another scene to be loaded to avoid path collision");
            while env::current_dir().unwrap() != static_working_dir().unwrap() {}
        }

        // Set the working directory to the scene filename
        env::set_current_dir(
            filename
                .parent()
                .expect("Scene filepath has no parent directory!"),
        )
        .expect("Could not set new working directory");

        let mut scenes = Vec::new();

        let mut multi_scene_config: MultiSceneConfig =
            toml::from_str(&toml_string).expect("Couldn't load multiples scenes. The file must describe an array of [[scene]] at the top level.");

        for scene_config in &mut multi_scene_config.scene {
            let scene = Scene::new(scene_config);
            // Set filename of the scene that created this config
            scene_config.filename = filename.clone();

            match scene_config.name.as_ref() {
                "" => info!("Scene loaded!"),
                name => info!("Scene loaded! ({})", name),
            }

            scenes.push(scene);
        }

        env::set_current_dir(static_working_dir().unwrap())
            .expect("Could not set saved working directory");

        scenes
    }

    /// Parses a shape while setting every cross reference between shapes, emitters and instances
    /// Note that the underlying configurations in ShapeConfig are also updated to contain correct
    /// keys referencing to the instance/emitter the point to.
    pub fn parse_and_update_shape_config(
        shape_config: &mut ShapeConfig,
        shapes: &mut ShapeSlab,
        emitters: &mut EmitterSlab,
        shape_keys: &mut Vec<ShapeKey>,
        emitter_keys: &mut Vec<EmitterKey>,
    ) {
        let shape: Shape = shape_config.clone().into();
        let shape_key = shapes.insert(shape);

        macro_rules! parse_shapes_with_instances {
            ($($shapevariant:ident),+) => {
                match shape_config {
                    $(ShapeConfig::$shapevariant(config) => {
                        let mut emitter_key = None;
                        if let Some(emitter_config) = config.emitter.as_mut() {
                            let key = match emitter_config {
                                EmitterConfig::Area(area_config) => {
                                    area_config.shape = shape_key;
                                    emitters.insert(Emitter::Area(area_config.clone().into()))
                                }
                                EmitterConfig::Collimated(collimated_config) => {
                                    collimated_config.shape = shape_key;
                                    emitters.insert(Emitter::Collimated(collimated_config.clone().into()))
                                }
                                _ => panic!("Only area or collimated emitters can be associated to shapes"),
                            };

                            shapes[shape_key].set_emitter(Some(key));

                            emitter_keys.push(key);
                            emitter_key = Some(key)
                        };

                        if let Some(configs) = config.instances.as_mut() {
                            for mut instance_config in configs {
                                instance_config.shape = shape_key;
                                instance_config.emitter = emitter_key;
                                let instance_key = shapes.insert(Shape::Instance(instance_config.clone().into()));
                                shape_keys.push(instance_key);
                            }
                        }

                        shape_keys.push(shape_key);
                    }),+

                }
            }
        }
        parse_shapes_with_instances!(TriangleMesh, Rectangle, Cube, Sphere)
    }
}
