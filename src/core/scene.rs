use super::{
    bbox::Bbox, bvh::BVH, emitters::Emitter, hittable::HitRecord, integrators::Integrator,
    ray::Ray, sensors::Sensor,
};
use crate::{
    core::hittable::Hittable,
    utils::{scenes::*, Float},
    RenderConfiguration,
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
    pub fn from_config(config: &RenderConfiguration) -> Scene {
        match config.scene_name.as_ref() {
            "susanne_scene" => susanne_scene(config),
            "cornell_box" => cornell_box(config),
            "cornell_box_smoke" => cornell_box_smoke(config),
            "riowir_first_weekend" => riowir_first_weekend(config),
            "riowir_second_weekend_moving" => riowir_second_weekend_moving(config),
            "riowir_second_weekend_lights" => riowir_second_weekend_lights(config),
            "riowir_second_weekend_final" => riowir_second_weekend_final(config),
            _ => panic!("Unrecognised scene \"{}\"", config.scene_name),
        }
    }
}

impl<'a> Hittable for Scene {
    fn ray_intersect(&self, ray: &Ray, t_min: Float, t_max: Float) -> Option<HitRecord> {
        self.bvh.root.ray_intersect(ray, t_min, t_max)
    }

    fn shadow_ray_intersect(&self, ray: &Ray, t_min: Float, t_max: Float) -> bool {
        self.bvh.root.shadow_ray_intersect(ray, t_min, t_max)
    }

    fn bbox(&self, time_start: Float, time_end: Float) -> Option<Bbox> {
        self.bvh.root.bbox(time_start, time_end)
    }

    fn is_emitter(&self) -> bool {
        false
    }

    fn emitter(&self) -> &Option<Emitter> {
        &None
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
