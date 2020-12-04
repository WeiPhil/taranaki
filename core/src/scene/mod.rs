pub mod scenes;

use self::scenes::*;

use super::{
    bbox::Bbox3f, bvh::BVH, integrators::Integrator, ray::Ray, sensors::Sensor, shapes::ItsRecord,
};
use crate::{
    config::RenderConfiguration,
    film::Film,
    utils::{random::PCG32, Float},
};
use std::fmt::Display;

/**
    A datastructure containing both the geometry of the scene (with all its attached shaders)
    and a sensor type independent of the geometry involved in the scene.
**/
pub struct Scene {
    /// The Bounding Volume Hierarchy (BVH) containing all the geometry of the scene
    pub bvh: BVH,
    /// The sensor used in the rendering process and used to generate rays
    pub sensor: Sensor,

    /// The integrator used to render the scene
    pub integrator: Integrator,
}

impl Scene {
    pub fn from_config(config: &RenderConfiguration, film: &Film) -> Scene {
        let mut scene = match config.scene_name.as_ref() {
            "debug_scene" => debug_scene(config, film),
            "bunny_scene" => bunny_scene(config, film),
            "susanne_sss" => susanne_sss(config, film),
            "susanne_instances" => susanne_instances(config, film),
            "cornell_box" => cornell_box(config, film),
            "cornell_box_smoke" => cornell_box_smoke(config, film),
            "riowir_first_weekend" => riowir_first_weekend(config, film),
            "riowir_second_weekend_moving" => riowir_second_weekend_moving(config, film),
            "riowir_second_weekend_lights" => riowir_second_weekend_lights(config, film),
            "riowir_second_weekend_final" => riowir_second_weekend_final(config, film),
            _ => panic!("Unrecognised scene \"{}\"", config.scene_name),
        };

        let mut rng = PCG32::new();

        scene.bvh.build(0.0, 1.0, &mut rng);
        scene
    }
}

impl Scene {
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
