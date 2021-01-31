use crate::{
    bbox::Bbox3f, bvh::BVH, emitters::Emitter, integrators::Integrator, kdtree::KDTree,
    lighthierarchy::LightHierarchy, ray::Ray, records::ItsRecord, samplers::Sampler,
    sensors::Sensor, shapes::Shape, utils::Float,
};
use std::{fmt::Debug, sync::Arc};

/**
    A datastructure containing both the geometry of the scene (with all its attached shaders)
    and a sensor type independent of the geometry involved in the scene.
**/
pub struct Scene {
    /// A Bounding Volume Hierarchy (BVH) acceleration datastructure
    pub bvh: BVH,

    /// A K-Dimensional Tree (KDTree) acceleration datastructure
    pub kdtree: KDTree,
    /// The sensor used in the rendering process and used to generate rays
    pub sensor: Sensor,

    /// The integrator used to render the scene
    pub integrator: Integrator,

    /// The sampler used to render the scene
    pub sampler: Sampler,

    /// A lighthierarchy
    pub lighthierarchy: LightHierarchy,

    shapes: Vec<Arc<Shape>>,

    emitters: Vec<Arc<Emitter>>,
}

impl Scene {
    pub fn empty(sensor: Sensor, integrator: Integrator, sampler: Sampler) -> Scene {
        Scene {
            sensor,
            integrator,
            sampler,
            bvh: BVH::new(),
            kdtree: KDTree::new(),
            lighthierarchy: LightHierarchy::default(),
            shapes: Vec::new(),
            emitters: Vec::new(),
        }
    }

    /// Initializes the scene components including the construction of the BVH
    pub fn init(&mut self) {
        self.kdtree.build();

        // self.bvh.build();
    }

    ///Adds a shape to the scene and to the underlying acceleration datastructure
    pub fn add_shape(&mut self, shape: Arc<Shape>) {
        self.kdtree.add_shape(shape.clone());
        // self.bvh.add_shape(shape.clone());
        self.shapes.push(shape);
    }
    ///Adds an emitter to the scene and to the underlying light hierarchy
    pub fn add_emitter(&mut self, emitter: Arc<Emitter>) {
        self.lighthierarchy.add_emitter(emitter.clone());
        self.emitters.push(emitter);
    }

    pub fn ray_intersect(&self, ray: &Ray) -> Option<ItsRecord> {
        self.bvh.ray_intersect(ray)
    }

    pub fn shadow_ray_intersect(&self, ray: &Ray) -> bool {
        self.bvh.shadow_ray_intersect(ray)
    }

    pub fn bbox(&self, time_start: Float, time_end: Float) -> Option<Bbox3f> {
        self.bvh.bbox(time_start, time_end)
    }
}

impl Debug for Scene {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "\nScene [ {:?},
                {:?},
            ]",
            self.bvh, self.sensor
        )
    }
}
