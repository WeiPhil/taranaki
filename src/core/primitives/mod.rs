pub mod movingsphere;
pub mod rectangle;
pub mod sphere;

use super::emitters::Emitter;
use crate::core::{hittable::Hittable, ray::Ray};
use crate::utils::Float;
pub use movingsphere::MovingSphere;
pub use rectangle::Rectangle;
pub use sphere::Sphere;
use std::fmt::Display;

pub enum Primitives {
    Sphere(Sphere),
    MovingSphere(MovingSphere),
    Rectangle(Rectangle),
}

impl Display for Primitives {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "{}",
            match self {
                Primitives::Sphere(primitive) => primitive.to_string(),
                Primitives::MovingSphere(primitive) => primitive.to_string(),
                Primitives::Rectangle(primitive) => primitive.to_string(),
            }
        )
    }
}

impl Hittable for Primitives {
    fn ray_intersect(
        &self,
        ray: &Ray,
        t_min: Float,
        t_max: Float,
    ) -> Option<super::hittable::HitRecord> {
        match self {
            Primitives::Sphere(primitive) => primitive.ray_intersect(ray, t_min, t_max),
            Primitives::MovingSphere(primitive) => primitive.ray_intersect(ray, t_min, t_max),
            Primitives::Rectangle(primitive) => primitive.ray_intersect(ray, t_min, t_max),
        }
    }
    fn shadow_ray_intersect(&self, ray: &Ray, t_min: Float, t_max: Float) -> bool {
        match self {
            Primitives::Sphere(primitive) => primitive.shadow_ray_intersect(ray, t_min, t_max),
            Primitives::MovingSphere(primitive) => {
                primitive.shadow_ray_intersect(ray, t_min, t_max)
            }
            Primitives::Rectangle(primitive) => primitive.shadow_ray_intersect(ray, t_min, t_max),
        }
    }
    fn bbox(&self, time_start: Float, time_end: Float) -> Option<super::bbox::Bbox> {
        match self {
            Primitives::Sphere(primitive) => primitive.bbox(time_start, time_end),
            Primitives::MovingSphere(primitive) => primitive.bbox(time_start, time_end),
            Primitives::Rectangle(primitive) => primitive.bbox(time_start, time_end),
        }
    }

    fn is_emitter(&self) -> bool {
        match self {
            Primitives::Sphere(primitive) => primitive.is_emitter(),
            Primitives::MovingSphere(primitive) => primitive.is_emitter(),
            Primitives::Rectangle(primitive) => primitive.is_emitter(),
        }
    }

    fn emitter(&self) -> &Option<Emitter> {
        match self {
            Primitives::Sphere(primitive) => primitive.emitter(),
            Primitives::MovingSphere(primitive) => primitive.emitter(),
            Primitives::Rectangle(primitive) => primitive.emitter(),
        }
    }
}
