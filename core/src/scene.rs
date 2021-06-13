use crate::{
    base::ray::Ray,
    base::{
        bbox::Bbox3f, configparsing::TnkiConfigId, ray::ShadowRay, records::ItsRecord,
        vector::Point3f, Ptr,
    },
    bsdfs::{BsdfConfig, BsdfPlugin},
    emitters::{Emitter, EmitterPlugin},
    kdtree::KdTree,
    lighthierarchy::LightHierarchy,
    sceneparser::{EmitterShapeRef, InstanceShapeRef, SceneParser},
    shapes::ShapePlugin,
};
use std::{fmt::Debug, sync::Arc};

use crate::{
    emitters::EmitterConfig,
    integrators::{Integrator, SamplingIntegratorConfig},
    samplers::{Sampler, SamplerConfig},
    sensors::Sensor,
    sensors::SensorConfig,
    shapes::Shape,
    shapes::ShapeConfig,
};

use serde::{Deserialize, Serialize};

/**
    A datastructure containing both the geometry of the scene (with all its attached shaders)
    and a sensor type independent of the geometry involved in the scene.
**/
pub struct Scene {
    /// An indicative name for a scene
    pub name: String,

    /// A K-Dimensional Tree (KDTree) acceleration datastructure
    pub kdtree: KdTree,

    /// The sensor used in the rendering process and used to generate rays
    pub sensor: Sensor,

    /// The integrator used to render the scene
    pub integrator: Integrator,

    /// The sampler used to render the scene
    pub sampler: Sampler,

    /// A lighthierarchy
    pub lighthierarchy: LightHierarchy,

    config: SceneConfig,

    initialised: bool,
}

/// Scene Configuration structure reprensenting a deserialised tnki file
#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct SceneConfig {
    pub name: String,
    pub sampler: SamplerConfig,
    pub integrator: SamplingIntegratorConfig,
    pub sensor: SensorConfig,
    pub shape: Vec<ShapeConfig>,
    pub emitter: Option<Vec<EmitterConfig>>,
}

/// Structure used to parse multiples scenes in a single file
#[derive(Deserialize, Serialize, Debug)]
pub struct MultiSceneConfig {
    pub scene: Vec<SceneConfig>,
}

impl Scene {
    /// Creates a new scene from a scene configuration
    pub fn new(config: SceneConfig) -> Scene {
        let config_clone = config.clone();
        let sensor: Sensor = config.sensor.into();
        let integrator = Integrator::Sampling(config.integrator.into());
        let sampler = config.sampler.into();

        let mut kdtree = KdTree::new();
        let mut lighthierarchy = LightHierarchy::new();
        // Parse all shapes and associated instances
        let mut all_emitter_shape_refs = Vec::new();
        let mut all_instance_shape_refs = Vec::new();
        let mut all_shapes = Vec::new();
        let mut all_emitters = Vec::new();

        for shape_config in config.shape {
            let (mut shapes, mut emitters, mut emitter_shape_refs, mut instance_shape_refs) =
                SceneParser::parse_shape_config(shape_config);

            all_emitter_shape_refs.append(&mut emitter_shape_refs);
            all_instance_shape_refs.append(&mut instance_shape_refs);

            all_shapes.append(&mut shapes);
            all_emitters.append(&mut emitters);
        }

        // Add all shapes to the kdtree
        for shape in all_shapes {
            kdtree.add_shape(shape);
        }

        // Add all associated emitter to the lighthierarchy
        for emitter in all_emitters {
            lighthierarchy.add_emitter(emitter);
        }

        // Parse and add all emitters (which are not associated with a shape)
        if let Some(emitter_configs) = config.emitter {
            for emitter_config in emitter_configs {
                lighthierarchy.add_emitter(emitter_config.into());
            }
        }

        let mut scene = Scene {
            name: config.name,
            sensor,
            integrator,
            sampler,
            kdtree,
            lighthierarchy,
            config: config_clone,
            initialised: false,
        };

        // Once the scene both owns the kdtree and lighthierarchy we can create all
        // the cyclic dependencies and setup the instances before the lighthierarchy and
        // kdtree are built
        scene.setup_references(all_emitter_shape_refs, all_instance_shape_refs);
        scene.init();

        scene
    }

    /// Before the lighthierarchy and the kdtree are built we create
    /// all the possible cyclic dependencies aswell as the link between instances
    /// and their associated shapes
    pub fn setup_references(
        &mut self,
        emitter_shape_refs: Vec<EmitterShapeRef>,
        instance_shape_refs: Vec<InstanceShapeRef>,
    ) {
        // Create all cyclic dependencies
        for EmitterShapeRef {
            emitter_id,
            shape_id,
        } in emitter_shape_refs
        {
            for emitter in self.lighthierarchy.emitters_mut() {
                if emitter.id() == emitter_id {
                    for shape in self.kdtree.shapes_mut() {
                        if shape.id() == shape_id {
                            let shape_ptr = unsafe { Ptr::new(shape as *mut Shape) };
                            let emitter_ptr = unsafe { Ptr::new(emitter as *mut Emitter) };

                            shape.set_emitter(emitter_ptr);
                            emitter.set_shape(shape_ptr);
                            break;
                        }
                    }
                }
            }
        }

        // Setup references for the instances
        for InstanceShapeRef {
            instance_id,
            shape_id,
        } in instance_shape_refs
        {
            for shape_instance in self.kdtree.shapes() {
                // This is necessary to allows us to take two mutable references
                let instance_ptr = shape_instance as *const Shape as *mut Shape;
                if shape_instance.id() == instance_id {
                    for shape in self.kdtree.shapes() {
                        if shape_id == shape.id() {
                            unsafe {
                                let shape_ptr = Ptr::new(shape as *const Shape as *mut Shape);
                                match instance_ptr.as_mut() {
                                    Some(Shape::Instance(instance)) => {
                                        instance.set_shape(shape_ptr)
                                    }
                                    _ => (),
                                }
                            }

                            break;
                        }
                    }
                }
            }
        }
    }

    /// Initializes the scene components, builds the acceleration datastructure
    /// and makes sure all the cyclic dependencies are set up.
    pub fn init(&mut self) {
        self.kdtree.build();

        let scene_bbox = self.bbox().unwrap();
        let scene_center = Point3f::from((scene_bbox.min.coords + scene_bbox.max.coords) * 0.5);

        self.lighthierarchy.build(scene_bbox, scene_center);

        self.initialised = true;
    }

    pub fn replace_bsdf(&mut self, id: TnkiConfigId, new_config: BsdfConfig) -> Result<(), &str> {
        for shape in self.kdtree.shapes_mut() {
            let bsdf = unsafe { Arc::get_mut_unchecked(shape.bsdf_mut()) };
            println!("bsdf {:?}", bsdf);
            if bsdf.id() == id {
                println!("replacing!");
                *bsdf = new_config.into();
                return Ok(());
            }
        }
        Err("Failed replacing bsdf")
    }

    pub fn ray_intersect(&self, ray: &Ray) -> Option<ItsRecord> {
        self.kdtree.ray_intersect(ray)
    }

    pub fn shadow_ray_intersect(&self, ray: &ShadowRay) -> bool {
        self.kdtree.shadow_ray_intersect(ray)
    }

    pub fn bbox(&self) -> Option<Bbox3f> {
        self.kdtree.bbox()
    }

    pub fn shapes(&self) -> &[Shape] {
        self.kdtree.shapes()
    }

    pub fn shapes_mut(&mut self) -> &mut [Shape] {
        self.kdtree.shapes_mut()
    }
}

impl Debug for Scene {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Scene")
            .field("name", &self.name)
            .field("kdtree", &self.kdtree)
            .field("sensor", &self.sensor)
            .field("integrator", &self.integrator)
            .field("sampler", &self.sampler)
            .field("lighthierarchy", &self.lighthierarchy)
            .field("shapes", &String::from("(omitted)"))
            .field("emitters", &String::from("(omitted)"))
            .finish()
    }
}
