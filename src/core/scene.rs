use super::{bbox::Bbox, bvh::BVH, emitters::Emitter, hittable::HitRecord, ray::Ray};
use crate::{core::hittable::Hittable, utils::Float};
use std::fmt::Display;

// pub struct Scene(pub Vec<Primitives>);
pub struct Scene(pub BVH);

impl<'a> Hittable for Scene {
    fn ray_intersect(&self, ray: &Ray, t_min: Float, t_max: Float) -> Option<HitRecord> {
        (self.0).root.ray_intersect(ray, t_min, t_max)
    }

    fn shadow_ray_intersect(&self, ray: &Ray, t_min: Float, t_max: Float) -> bool {
        (self.0).root.shadow_ray_intersect(ray, t_min, t_max)
    }

    fn bbox(&self, time_start: Float, time_end: Float) -> Option<Bbox> {
        (self.0).root.bbox(time_start, time_end)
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
            "\nScene [ {} 
            ]",
            self.0,
        )
    }
}
