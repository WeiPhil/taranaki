pub mod scenes;

use self::scenes::*;

use super::{
    bbox::Bbox3f, bvh::BVH, integrators::Integrator, ray::Ray, sensors::Sensor, shapes::ItsRecord,
};
use crate::{
    config::RenderConfiguration,
    emitters::Emitter,
    film::Film,
    lighthierarchy::LightHierarchy,
    shapes::Shape,
    utils::{random::PCG32, Float},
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

    /// A lighthierarchy
    pub lighthierarchy: LightHierarchy,

    shapes: Vec<Arc<Shape>>,

    emitters: Vec<Arc<Emitter>>,
}

impl Scene {
    pub fn from_config(config: &RenderConfiguration, film: &Film) -> Scene {
        let mut scene = match config.scene_name.as_ref() {
            "ajax_simple" => ajax_simple(config, film),
            // "debug_scene" => debug_scene(config, film),
            "bunny_scene" => bunny_scene(config, film),
            // "susanne_sss" => susanne_sss(config, film),
            // "susanne_instances" => susanne_instances(config, film),
            // "cornell_box" => cornell_box(config, film),
            // "cornell_box_smoke" => cornell_box_smoke(config, film),
            // "riowir_first_weekend" => riowir_first_weekend(config, film),
            // "riowir_second_weekend_moving" => riowir_second_weekend_moving(config, film),
            // "riowir_second_weekend_lights" => riowir_second_weekend_lights(config, film),
            // "riowir_second_weekend_final" => riowir_second_weekend_final(config, film),
            _ => panic!("Unrecognised scene \"{}\"", config.scene_name),
        };

        scene.init();
        scene
    }

    pub fn empty(sensor: Sensor, integrator: Integrator) -> Scene {
        Scene {
            sensor,
            integrator,
            bvh: BVH::new(),
            lighthierarchy: LightHierarchy::new(),
            shapes: Vec::new(),
            emitters: Vec::new(),
        }
    }

    fn init(&mut self) {
        self.bvh.build()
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

    pub fn ray_intersect(&self, ray: &Ray, t_min: Float, t_max: Float) -> Option<ItsRecord> {
        self.bvh.ray_intersect(ray, t_min, t_max)
    }

    pub fn shadow_ray_intersect(&self, ray: &Ray, t_min: Float, t_max: Float) -> bool {
        self.bvh.shadow_ray_intersect(ray, t_min, t_max)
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
