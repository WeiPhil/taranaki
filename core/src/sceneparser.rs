use crate::{
    base::configparsing::TnkiConfigId,
    emitters::EmitterPlugin,
    emitters::{Emitter, EmitterConfig},
    scene::{MultiSceneConfig, Scene, SceneConfig},
    shapes::ShapeConfig,
    shapes::{Shape, ShapePlugin},
};

use std::{fs, path::Path};

pub struct SceneParser;

pub struct EmitterShapeRef {
    pub shape_id: TnkiConfigId,
    pub emitter_id: TnkiConfigId,
}

pub struct InstanceShapeRef {
    pub shape_id: TnkiConfigId,
    pub instance_id: TnkiConfigId,
}

impl SceneParser {
    /**
     *  Parses a .tnki scene file and builds a new scene and associated film.
     *  During the parsing the working directory is temporarily set to the scene file
     *  for intuitive scene description.
     */
    pub fn parse_scene_from_file(filename: &Path) -> Scene {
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

        let scene = Scene::new(config);
        // TODO: check that the film has a format that corresponds to the output filename to avoid
        // rendering when an incorrect combination is specified in advance.

        std::env::set_current_dir(current_working_dir)
            .expect("Could not set saved working directory");

        match scene_name.as_ref() {
            "" => info!("Scene loaded!"),
            name => info!("Scene loaded! ({})", name),
        }
        debug!("\n{:#?}", scene);

        scene
    }

    /**
     *  Loads a .tnki file describing multiple scenes.
     *  During the parsing the working directory is temporarily set to the scene file
     *  for intuitive scene description.
     */
    pub fn parse_multi_scene_from_file(filename: &Path) -> Vec<Scene> {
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
            let scene = Scene::new(config);

            match scene_name.as_ref() {
                "" => info!("Scene loaded!"),
                name => info!("Scene loaded! ({})", name),
            }

            scenes.push(scene);
        }

        std::env::set_current_dir(current_working_dir)
            .expect("Could not set saved working directory");

        scenes
    }

    pub fn parse_shape_config(
        shape_config: ShapeConfig,
    ) -> (
        Vec<Shape>,
        Vec<Emitter>,
        Vec<EmitterShapeRef>,
        Vec<InstanceShapeRef>,
    ) {
        // macro_rules! parse_shapes_with_instances {
        //     ($($shapevariant:ident),+) => {
        //         {
        //         match shape_config {
        //             // $(ShapeConfig::$shapevariant(config) => {
        //                 let mut shape : Shape = shape_config.into();

        //                 if let Some(emitter_config) = config.emitter {
        //                     match emitter_config {
        //                         EmitterConfig::Area(mut area_config) =>{
        //                             area_config.shape = ShapeRefPtr(&shape as *const Shape);
        //                             let emitter = Emitter::Area(area_config.into());
        //                             shape.set_emitter(EmitterRefPtr(&emitter as *const Emitter));
        //                             println!("shape after creation {:?}",shape.get_shape_id());
        //                             println!("shape after creation emit {:?}",shape.emitter());
        //                             emitters.push(emitter);
        //                             // match shape {
        //                             //     Shape::$shapevariant(inner_shape) => {
        //                             //         inner_shape.set_emitter(EmitterRefPtr(&emitter as *const Emitter));
        //                             //         emitters.push(emitter);
        //                             //     }
        //                             //     _ => panic!("Can't set any emitter for this shape variant")
        //                             // }
        //                         },
        //                         EmitterConfig::Collimated(mut collimated_config) =>{
        //                             collimated_config.shape = ShapeRefPtr(&shape as *const Shape);
        //                             let emitter = Emitter::Collimated(collimated_config.into());
        //                             match &mut shape {
        //                                 Shape::$shapevariant(inner_shape) => {
        //                                     inner_shape.set_emitter(EmitterRefPtr(&emitter  as *const Emitter));
        //                                     emitters.push(emitter);
        //                                 }
        //                                 _ => panic!("Can't set any emitter for this shape variant")
        //                             }
        //                         },
        //                         _ => panic!("Only area emitters can be assigned to shapes")
        //                     }
        //                 }

        //                 println!("shape after creation 2 : {:?}",shape.get_shape_id());
        //                 println!("shape after creation 2 emit: {:?}",shape.emitter());

        //                 if let Some(configs) = config.instances {
        //                     for mut instance_config in configs {
        //                         instance_config.shape = ShapeRefPtr(&shape as *const Shape);
        //                         // Instances are emitters if they reference a shape that acts as emitter only
        //                         shapes.push(Shape::Instance(instance_config.into()))
        //                     }
        //                 }
        //                 shapes.push(shape);

        //                 (shapes,emitters)
        //             // }),+
        //         }
        //     }
        //     };
        // }

        let mut shapes = Vec::new();
        let mut emitters = Vec::new();
        let mut emitter_shape_refs = Vec::new();
        let mut instance_shape_refs = Vec::new();

        let shape: Shape = shape_config.clone().into();

        macro_rules! parse_shapes_with_instances {
            ($($shapevariant:ident),+) => {
                match shape_config {
                    $(ShapeConfig::$shapevariant(config) => {
                        if let Some(emitter_config) = config.emitter {
                            match emitter_config {
                                EmitterConfig::Area(_) => (),
                                EmitterConfig::Collimated(_) => (),
                                _ => panic!("Only area or collimated emitters can be associated to shapes"),
                            }
                            let emitter: Emitter = emitter_config.into();
                            emitter_shape_refs.push(EmitterShapeRef {
                                emitter_id: emitter.id(),
                                shape_id: shape.id(),
                            });
                            emitters.push(emitter);
                        }

                        if let Some(configs) = config.instances {
                            for instance_config in configs {
                                let instance = Shape::Instance(instance_config.into());
                                instance_shape_refs.push(InstanceShapeRef {
                                    shape_id: shape.id(),
                                    instance_id: instance.id(),
                                });
                                shapes.push(instance)
                            }
                        }

                        shapes.push(shape);

                        (shapes, emitters, emitter_shape_refs, instance_shape_refs)
                    }),+
                }
            }
        }

        parse_shapes_with_instances!(TriangleMesh, Rectangle, Cube, Sphere)
    }
}
