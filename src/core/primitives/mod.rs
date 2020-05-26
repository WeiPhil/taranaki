pub mod movingsphere;
pub mod sphere;

use crate::core::{hittable::Hittable, ray::Ray};
use crate::utils::Float;
pub use movingsphere::MovingSphere;
pub use sphere::Sphere;
use std::fmt::Display;

pub enum Primitives {
    Sphere(Sphere),
    MovingSphere(MovingSphere),
}

impl Display for Primitives {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "{}",
            match self {
                Primitives::Sphere(sphere) => sphere.to_string(),
                Primitives::MovingSphere(moving_sphere) => moving_sphere.to_string(),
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
        }
    }
    fn shadow_ray_intersect(&self, ray: &Ray, t_min: Float, t_max: Float) -> bool {
        match self {
            Primitives::Sphere(primitive) => primitive.shadow_ray_intersect(ray, t_min, t_max),
            Primitives::MovingSphere(primitive) => {
                primitive.shadow_ray_intersect(ray, t_min, t_max)
            }
        }
    }
    fn bbox(&self, time_start: Float, time_end: Float) -> Option<super::bbox::Bbox> {
        match self {
            Primitives::Sphere(primitive) => primitive.bbox(time_start, time_end),
            Primitives::MovingSphere(primitive) => primitive.bbox(time_start, time_end),
        }
    }
}
