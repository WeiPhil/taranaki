use crate::{
    base::ray::Ray,
    base::{bbox::Bbox3f, ray::ShadowRay, records::ItsRecord, vector::Point3f},
    emitters::Emitter,
    kdtree::KdTree,
    lighthierarchy::LightHierarchy,
    sceneparser::SceneParser,
};
use std::fmt::Debug;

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

use slotmap::{new_key_type, SlotMap};

new_key_type! {
    pub struct ShapeKey;
}

new_key_type! {
    pub struct EmitterKey;
}

pub type ShapeMap = SlotMap<ShapeKey, Shape>;
pub type EmitterMap = SlotMap<EmitterKey, Emitter>;

/**
    A datastructure containing both the geometry of the scene (with all its attached shaders)
    and a sensor type independent of the geometry involved in the scene.
**/
pub struct Scene {
    /// An indicative name for a scene
    pub name: String,

    /// A K-Dimensional Tree (KDTree) acceleration datastructure
    kdtree: KdTree,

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

        // Parse all shapes and associated instances
        let mut shapes = ShapeMap::with_key();
        let mut emitters = EmitterMap::with_key();
        let mut shape_keys = Vec::new();
        let mut emitter_keys = Vec::new();

        for shape_config in config.shape {
            SceneParser::parse_shape_config(
                shape_config,
                &mut shapes,
                &mut emitters,
                &mut shape_keys,
                &mut emitter_keys,
            );
        }

        // Parse and add all emitters (which are not associated with a shape)
        if let Some(emitter_configs) = config.emitter {
            for emitter_config in emitter_configs {
                emitter_keys.push(emitters.insert(emitter_config.into()));
            }
        }

        let kdtree = KdTree::new(shapes, shape_keys);

        let lighthierarchy = LightHierarchy::new(emitters, emitter_keys);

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

        scene.init();

        scene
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

    // pub fn replace_bsdf(&mut self, id: TnkiConfigId, new_config: BsdfConfig) -> Result<(), &str> {
    //     for shape in self.kdtree.shapes_mut() {
    //         let bsdf = unsafe { Arc::get_mut_unchecked(shape.bsdf_mut()) };
    //         println!("bsdf {:?}", bsdf);
    //         if bsdf.id() == id {
    //             println!("replacing!");
    //             *bsdf = new_config.into();
    //             return Ok(());
    //         }
    //     }
    //     Err("Failed replacing bsdf")
    // }

    pub fn ray_intersect(&self, ray: &Ray) -> Option<ItsRecord> {
        self.kdtree.ray_intersect(ray)
    }

    pub fn shadow_ray_intersect(&self, ray: &ShadowRay) -> bool {
        self.kdtree.shadow_ray_intersect(ray)
    }

    pub fn bbox(&self) -> Option<Bbox3f> {
        self.kdtree.bbox()
    }

    pub fn shape(&self, shape_key: ShapeKey) -> &Shape {
        self.kdtree.shape(shape_key)
    }

    pub fn emitter(&self, emitter_key: EmitterKey) -> &Emitter {
        self.lighthierarchy.emitter(emitter_key)
    }

    // pub fn shapes(&self) -> &[Shape] {
    //     self.kdtree.shapes()
    // }

    // pub fn shapes_mut(&mut self) -> &mut [Shape] {
    //     self.kdtree.shapes_mut()
    // }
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
