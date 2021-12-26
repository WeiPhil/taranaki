use std::{fs, path::PathBuf};

use crate::{
    accel::{ShapeKey, ShapeSlab},
    base::filemanager::{FileManager, FileManagerError},
    emitters::EmitterConfig,
    lighthierarchy::{EmitterKey, EmitterSlab},
    scene::{MultiSceneConfig, Scene, SceneConfig},
    shapes::Shape,
    shapes::ShapeConfig,
};

pub struct SceneParser;

impl SceneParser {
    /**
     *  Parses a .tnki scene file and builds a new scene and associated film.
     *  During the parsing the working directory is temporarily set to the scene file
     *  for intuitive scene description.
     */
    pub fn parse_scene_from_file<P: Into<PathBuf>>(filename: P) -> (Scene, SceneConfig) {
        let filename = match FileManager::resolve(filename) {
            Err(FileManagerError::FilenameNotInPath(missing_file)) => {
                panic!(
                    "The specified scene file {:?} does not exist on disk",
                    missing_file
                )
            }
            Ok(file) => file,
        };

        if let Some(scene_directory) = filename.parent() {
            debug!("Adding '{}' to the path manager", scene_directory.display());
            FileManager::add_path(scene_directory);
        }

        let toml_string =
            fs::read_to_string(&filename).expect("The specified scene file couldn't be loaded!");

        let mut scene_config: SceneConfig = toml::from_str(&toml_string).unwrap();

        // Set filename of the scene that created this config
        scene_config.filename = filename;

        // This is the only time we need to clone the scene config
        // The clone is consumed to generate the scene while the main configuration is kept
        // to further modify the scene through scene_edits.
        let scene = Scene::new(scene_config.clone());

        // TODO: check that the film has a format that corresponds to the output filename to avoid
        // rendering when an incorrect combination is specified in advance.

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
    pub fn parse_multi_scene_from_file<P: Into<PathBuf>>(filename: P) -> Vec<Scene> {
        let filename = match FileManager::resolve(filename) {
            Err(FileManagerError::FilenameNotInPath(missing_file)) => {
                panic!(
                    "The specified scene file {:?} does not exist on disk",
                    missing_file
                )
            }
            Ok(file) => file,
        };

        if let Some(scene_directory) = filename.parent() {
            debug!("Adding '{}' to the path manager", scene_directory.display());
            FileManager::add_path(scene_directory);
        }

        let toml_string =
            fs::read_to_string(&filename).expect("The specified scene file couldn't be loaded!");

        let mut scenes = Vec::new();

        let mut multi_scene_config: MultiSceneConfig =
            toml::from_str(&toml_string).expect("Couldn't load multiples scenes. The file must describe an array of [[scene]] at the top level.");

        for scene_config in &mut multi_scene_config.scene {
            // Set filename of the scene that created this config

            scene_config.filename = filename.clone();

            // This is the only time we need to clone the scene config
            // The clone is consumed to generate the scene while the main configuration is kept
            // to further modify the scene through scene_edits.
            let scene = Scene::new(scene_config.clone());

            match scene_config.name.as_ref() {
                "" => info!("Scene loaded!"),
                name => info!("Scene loaded! ({})", name),
            }

            scenes.push(scene);
        }

        scenes
    }

    /// Parses any nested emitter in the shape (if any) and adds it to the emitter slab./
    /// If an emitter was found, also return the associated key that can be used to set the
    /// emitter of the shape.
    pub fn extract_emitter(
        shape_config: &ShapeConfig,
        shape_key: ShapeKey,
        emitters: &mut EmitterSlab,
    ) -> Option<EmitterKey> {
        macro_rules! parse_shapes {
            ($($shapevariant:ident),+) => {
                match shape_config {
                    $(ShapeConfig::$shapevariant(config) => {
                        if let Some(emitter_config) = &config.emitter{
                            let mut extracted_emitter_config = emitter_config.clone();
                            match &mut extracted_emitter_config {
                                EmitterConfig::Area(area_config) => {
                                    area_config.shape = shape_key;
                                }
                                EmitterConfig::Collimated(collimated_config) => {
                                    collimated_config.shape = shape_key;
                                }
                                _ => panic!("Only area or collimated emitters can be associated to shapes"),
                            };
                            return Some(emitters.insert(extracted_emitter_config.into()));
                        };
                    }),+
                    _ => {}
                }
            }
        }
        parse_shapes!(TriangleMesh, Rectangle, Cube, Sphere);
        None
    }

    /// Parses and creates the shape from a configuration. It also creates and add any nested instances to the shape slab (if any).
    /// Returns the associated shape key aswell as the keys of any linked instances.
    pub fn extract_shape_and_instances(
        shape_config: &ShapeConfig,
        shapes: &mut ShapeSlab,
    ) -> (ShapeKey, Vec<ShapeKey>) {
        let mut instance_keys = Vec::new();
        let shape_key = shapes.insert(shape_config.clone().into());

        match shape_config {
            ShapeConfig::Aggregate(config) => {
                if let Some(configs) = &config.instances {
                    for inst_conf in configs {
                        let mut instance_config = inst_conf.clone();
                        instance_config.shape = shape_key;
                        let instance = Shape::Instance(instance_config.into());
                        if let Shape::Instance(o) = &instance {
                            println!("instance shape key : {}", o.shape());
                        }
                        let instance_key = shapes.insert(instance);
                        instance_keys.push(instance_key);
                    }
                }
            }
            _ => {}
        }

        (shape_key, instance_keys)
    }
}
