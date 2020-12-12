use super::{
    bbox::Bbox3f, bvh::BVH, integrators::Integrator, ray::Ray, sensors::Sensor, shapes::ItsRecord,
};
use crate::{
    emitters::Emitter, lighthierarchy::LightHierarchy, samplers::Sampler, shapes::Shape,
    utils::Float,
};
use std::{fmt::Display, sync::Arc};

/**
    A datastructure containing both the geometry of the scene (with all its attached shaders)
    and a sensor type independent of the geometry involved in the scene.
**/
pub struct Scene {
    /// A Bounding Volume Hierarchy (BVH) acceleration datastructure
    pub bvh: BVH,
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
            lighthierarchy: LightHierarchy::default(),
            shapes: Vec::new(),
            emitters: Vec::new(),
        }
    }

    /// Initializes the scene components including the construction of the BVH
    pub fn init(&mut self) {
        self.bvh.build();
    }

    ///Adds a shape to the scene and to the underlying acceleration datastructure
    pub fn add_shape(&mut self, shape: Arc<Shape>) {
        self.bvh.add_shape(shape.clone());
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

/// Printing MovingSphere
impl Display for Scene {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "\nScene [ {},
                {},
            ]",
            self.bvh, self.sensor
        )
    }
}
