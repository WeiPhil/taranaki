use std::{fs, path::PathBuf};

use crate::{
    accel::{ShapeAccelConfig, ShapeAccelInterface, ShapeKey, ShapeMap},
    base::filemanager::{FileManager, FileManagerError},
    bsdfs::{Bsdf, BsdfConfig, BsdfKey, BsdfMap},
    emitters::EmitterConfig,
    lighthierarchy::{EmitterKey, LightHierarchy},
    scene::{MultiSceneConfig, Scene, SceneConfig},
    shapes::{Instance, Shape, ShapeConfig, ShapeInterface},
};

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
    let scene = Scene::from(scene_config.clone());

    // TODO: check that the film has a format that corresponds to the output filename to avoid
    // rendering when an incorrect combination is specified in advance.

    match scene_config.name.as_ref() {
        "" => info!("Scene loaded!"),
        name => info!("Scene loaded! ({})", name),
    }
    trace!("{:#?}", scene);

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
        let scene = Scene::from(scene_config.clone());

        match scene_config.name.as_ref() {
            "" => info!("Scene loaded!"),
            name => info!("Scene loaded! ({})", name),
        }

        scenes.push(scene);
    }

    scenes
}

/// Parses am emitter config given its associated shape key
/// and returns the emitter key assigned
pub fn extract_shape_emitter(
    mut emitter_config: EmitterConfig,
    shape_key: ShapeKey,
    lighthierarchy: &mut LightHierarchy,
) -> EmitterKey {
    match &mut emitter_config {
        EmitterConfig::AreaEmitter(area_config) => {
            area_config.shape = shape_key;
        }
        EmitterConfig::CollimatedEmitter(collimated_config) => {
            collimated_config.shape = shape_key;
        }
        _ => panic!("Only area or collimated emitters can be associated to shapes"),
    };
    lighthierarchy.add_emitter(emitter_config.into())
}

/// Parses and creates a shape from a configuration.
/// This also creates and add any instances and bsdfs to the shapes (if any).
/// Returns the associated shape key aswell as the keys of any linked instances.
pub fn extract_shape_emitter_bsdf_and_instances(
    shape_config: ShapeConfig,
    shapes: &mut ShapeMap,
    bsdfs: &mut BsdfMap,
    lighthierarchy: &mut LightHierarchy,
) -> (ShapeKey, Vec<ShapeKey>) {
    let shape = shape_config.clone().into();
    let shape_key = shapes.insert(shape);
    let mut instance_keys = Vec::new();

    macro_rules! parse_shapes {
            ($($shapevariant:ident),+) => {
                match shape_config {
                    ShapeConfig::Aggregate(config) => {
                        // Special case of the aggregate config
                        for inst_conf in config.instances {
                            // Set Shape
                            let mut instance_config = inst_conf.clone();
                            instance_config.shape = shape_key;
                            let mut instance : Instance = instance_config.into();
                            // Set Bsdf
                            if let Some(bsdf_config) = inst_conf.bsdf {
                                let bsdf_key = extract_bsdfs(bsdf_config,bsdfs);
                                instance.set_bsdf(bsdf_key);
                            }
                            let instance_key = shapes.insert(Shape::Instance(instance));
                            instance_keys.push(instance_key);
                        }

                        let nested_shape_keys =
                             extract_accel(*config.accel, shapes, bsdfs,lighthierarchy);

                        match &mut shapes[shape_key] {
                            Shape::Aggregate(aggregate) => {
                                aggregate.accel_mut().set_shapes(nested_shape_keys)
                            }
                            _ => unreachable!(),
                        }
                    }
                    $(ShapeConfig::$shapevariant(config) => {
                         // Set potential emitter
                        if let Some(emitter_config) = config.emitter {
                            let emitter_key =
                                extract_shape_emitter(emitter_config, shape_key, lighthierarchy);
                                shapes[shape_key].set_emitter(Some(emitter_key));
                        };
                        // Set Bsdf
                        let bsdf_key = extract_bsdfs(config.bsdf,bsdfs);
                        shapes[shape_key].set_bsdf(bsdf_key);
                    }),+
                    ShapeConfig::Instance(_) => {
                        panic!("Can't parse instance that are not in an aggregate shape")
                    }
                }
            }
        }
    parse_shapes!(TriangleMesh, Rectangle, Cube, Sphere);

    (shape_key, instance_keys)
}

/// Parses and creates the bsdfs from a bsdf configuration and return the top level bsdf key associated with the shape
/// Certain bsdfs have nested bsdfs that need special treatment
pub fn extract_bsdfs(bsdf_config: BsdfConfig, bsdfs: &mut BsdfMap) -> BsdfKey {
    // Recursively add all nested bsdfs
    match bsdf_config {
        BsdfConfig::BumpMap(config) => {
            let parent_key = bsdfs.insert(BsdfConfig::BumpMap(config.clone()).into());

            let child_bsdf_key = extract_bsdfs(*config.bsdf, bsdfs);

            if let Bsdf::BumpMap(bumpmap) = &mut bsdfs[parent_key] {
                bumpmap.set_bsdf(child_bsdf_key);
            }

            parent_key
        }
        BsdfConfig::NormalMap(config) => {
            let parent_key = bsdfs.insert(BsdfConfig::NormalMap(config.clone()).into());

            let child_bsdf_key = extract_bsdfs(*config.bsdf, bsdfs);

            if let Bsdf::NormalMap(normalmap) = &mut bsdfs[parent_key] {
                normalmap.set_bsdf(child_bsdf_key);
            }

            parent_key
        }
        BsdfConfig::DoubleSided(config) => {
            let parent_key = bsdfs.insert(BsdfConfig::DoubleSided(config.clone()).into());

            let front_bsdf_key = extract_bsdfs(*config.bsdf, bsdfs);

            if let Bsdf::DoubleSided(doublesided) = &mut bsdfs[parent_key] {
                doublesided.set_bsdf(front_bsdf_key);
            }

            if let Some(back_bsdf) = config.back_bsdf {
                let back_bsdf_key = extract_bsdfs(*back_bsdf, bsdfs);

                if let Bsdf::DoubleSided(doublesided) = &mut bsdfs[parent_key] {
                    doublesided.set_back_bsdf(back_bsdf_key);
                }
            } else {
                if let Bsdf::DoubleSided(doublesided) = &mut bsdfs[parent_key] {
                    doublesided.set_back_bsdf(front_bsdf_key);
                }
            }

            parent_key
        }
        other_config => bsdfs.insert(other_config.into()),
    }
}

/// Parses and creates shapes from a nested acceleration configuration.
/// It also creates and add any instances to the shapes (if any).
/// Returns the associated shape key aswell as the keys of any linked instances.
pub fn extract_accel(
    accel_config: ShapeAccelConfig,
    shapes: &mut ShapeMap,
    bsdfs: &mut BsdfMap,
    lighthierarchy: &mut LightHierarchy,
) -> Vec<ShapeKey> {
    let shape_configs = match accel_config {
        ShapeAccelConfig::KdTree(config) => config.shapes,
        ShapeAccelConfig::Bvh(config) => config.shapes,
        ShapeAccelConfig::Plain(config) => config.shapes,
    };

    let mut shape_keys = Vec::new();

    for shape_config in shape_configs {
        let (shape_key, instance_keys) =
            extract_shape_emitter_bsdf_and_instances(shape_config, shapes, bsdfs, lighthierarchy);
        shape_keys.push(shape_key);
        for instance_key in instance_keys {
            shape_keys.push(instance_key);
        }
    }

    shape_keys
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn collect_tnki_files(dir: &Path, out: &mut Vec<PathBuf>) {
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    collect_tnki_files(&path, out);
                } else if path.extension().and_then(|s| s.to_str()) == Some("tnki") {
                    out.push(path);
                }
            }
        }
    }

    #[test]
    fn test_all_scene_configs_parse() {
        let scenes_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/scenes");
        let mut files = Vec::new();
        collect_tnki_files(&scenes_dir, &mut files);
        assert!(!files.is_empty());

        let mut failures = Vec::new();
        for file in files {
            let content = fs::read_to_string(&file).unwrap();
            let res: Result<SceneConfig, _> = toml::from_str(&content);
            if let Err(e) = res {
                let multi_res: Result<MultiSceneConfig, _> = toml::from_str(&content);
                if multi_res.is_err() {
                    failures.push(format!("{}: {}", file.display(), e));
                }
            }
        }
        assert!(
            failures.is_empty(),
            "Failed to parse scenes:\n{}",
            failures.join("\n")
        );
    }
}
