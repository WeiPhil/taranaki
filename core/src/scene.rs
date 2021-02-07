use crate::{
    base::ray::Ray,
    base::{bbox::Bbox3f, records::ItsRecord},
    emitters::Emitter,
    integrators::Integrator,
    kdtree::KDTree,
    lighthierarchy::LightHierarchy,
    samplers::Sampler,
    sensors::Sensor,
    shapes::Shape,
};
use std::{fmt::Debug, sync::Arc};

/**
    A datastructure containing both the geometry of the scene (with all its attached shaders)
    and a sensor type independent of the geometry involved in the scene.
**/
pub struct Scene {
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

/// A trait that can be implemented by members of the scene.
/// This is usefull when a plugin needs additional information about the scene
/// after the acceleration datastructure and has been set.
#[enum_dispatch]
pub trait ConfigureWithScene
where
    Self: Sized,
{
    fn configure_with_scene(&mut self, _scene: &mut Scene) {
        ()
    }
}

impl Scene {
    pub fn empty(sensor: Sensor, integrator: Integrator, sampler: Sampler) -> Scene {
        Scene {
            sensor,
            integrator,
            sampler,
            kdtree: KDTree::new(),
            lighthierarchy: LightHierarchy::default(),
            shapes: Vec::new(),
            emitters: Vec::new(),
        }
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

    pub fn shadow_ray_intersect(&self, ray: &Ray) -> bool {
        self.kdtree.shadow_ray_intersect(ray)
    }

    pub fn bbox(&self) -> Option<Bbox3f> {
        self.kdtree.bbox()
    }
}

impl Debug for Scene {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "\nScene [ {:?},
                {:?},
            ]",
            self.kdtree, self.sensor
        )
    }
}
