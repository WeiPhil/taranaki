use crate::{
    base::ray::Ray,
    base::{bbox::Bbox3f, configparsing::TnkiConfigId, ray::ShadowRay, records::ItsRecord},
    bsdfs::{BsdfConfig, BsdfPlugin},
    kdtree::KdTree,
    lighthierarchy::LightHierarchy,
    sceneparser::SceneParser,
    shapes::ShapePlugin,
};
use std::{fmt::Debug, sync::Arc};

use crate::{
    emitters::{Emitter, EmitterConfig},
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
#[derive(Clone)]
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

    /// A list of all the shapes present in the scene including instanced ones
    shapes: Vec<Arc<Shape>>,

    /// A list of all the shapes
    emitters: Vec<Arc<Emitter>>,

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

/// A trait that can be implemented by members of the scene.
/// This is usefull when a plugin needs additional information about the scene
/// after the acceleration datastructure has been set.
#[enum_dispatch]
pub trait ConfigureWithScene
where
    Self: Sized,
{
    fn configure_with_scene(&mut self, _scene: &mut Scene) {}
}

impl Scene {
    /// Creates a new scene from a scene configuration
    pub fn new(config: SceneConfig) -> Scene {
        let config_clone = config.clone();
        let sensor: Sensor = config.sensor.into();
        let integrator = Integrator::Sampling(config.integrator.into());
        let sampler = config.sampler.into();

        let mut scene = Scene {
            name: config.name,
            sensor,
            integrator,
            sampler,
            kdtree: KdTree::new(),
            lighthierarchy: LightHierarchy::default(),
            shapes: Vec::new(),
            emitters: Vec::new(),
            config: config_clone,
            initialised: false,
        };

        // Parse all shapes and associated instances
        for shape_config in config.shape {
            let shapes_emitters = SceneParser::parse_shape_config(shape_config);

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

        scene
    }

    /// Initializes the scene components and build the acceleration datastructure
    pub fn init(&mut self) {
        self.kdtree.build();
        // Configure all the plugins that implement ConfigureWithScene
        let mut configured_emitters = self.emitters.clone();
        for emitter in &mut configured_emitters {
            unsafe { Arc::get_mut_unchecked(emitter).configure_with_scene(self) };
        }
        self.emitters = configured_emitters;
        self.initialised = true;
    }

    pub fn replace_bsdf(&mut self, id: TnkiConfigId, new_config: BsdfConfig) -> Result<(), &str> {
        for shape in &mut self.shapes {
            let shape = unsafe { Arc::get_mut_unchecked(shape) };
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

    ///Adds a shape to the scene and to the underlying acceleration datastructure
    pub fn add_shape(&mut self, shape: Arc<Shape>) {
        self.kdtree.add_shape(shape.clone());
        self.shapes.push(shape);
    }
    ///Adds an emitter to the scene and to the underlying light hierarchy
    pub fn add_emitter(&mut self, emitter: Arc<Emitter>) {
        self.lighthierarchy.add_emitter(emitter.clone());
        self.emitters.push(emitter);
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

    pub fn shapes(&self) -> &Vec<Arc<Shape>> {
        &self.shapes
    }

    pub fn shapes_mut(&mut self) -> &mut Vec<Arc<Shape>> {
        &mut self.shapes
    }

    pub fn config(&mut self) -> &mut Vec<Arc<Shape>> {
        &mut self.shapes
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
