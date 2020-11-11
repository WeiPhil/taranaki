pub mod cube;
pub mod instance;
pub mod instancerot;
pub mod mesh;
pub mod movingsphere;
pub mod rectangle;
pub mod sphere;

use super::{emitters::Emitter, mediums::Medium};
use crate::core::{hittable::Hittable, ray::Ray};
use crate::utils::Float;
pub use cube::Cube;
pub use instance::Instance;
pub use instancerot::InstanceRot;
pub use mesh::Mesh;
pub use movingsphere::MovingSphere;
pub use rectangle::Rectangle;
pub use sphere::Sphere;
use std::fmt::Display;

pub enum Primitive {
    Mesh(Mesh),
    Sphere(Sphere),
    MovingSphere(MovingSphere),
    Rectangle(Rectangle),
    Cube(Cube),
    Instance(Instance),
    InstanceRot(InstanceRot),
    Medium(Medium),
}

impl Display for Primitive {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "{}",
            match self {
                Primitive::Mesh(primitive) => primitive.to_string(),
                Primitive::Sphere(primitive) => primitive.to_string(),
                Primitive::MovingSphere(primitive) => primitive.to_string(),
                Primitive::Rectangle(primitive) => primitive.to_string(),
                Primitive::Cube(primitive) => primitive.to_string(),
                Primitive::Instance(primitive) => primitive.to_string(),
                Primitive::InstanceRot(primitive) => primitive.to_string(),
                Primitive::Medium(primitive) => match primitive {
                    Medium::Homogeneous(medium) => medium.to_string(),
                },
            }
        )
    }
}

impl<'a> Hittable for Primitive {
    fn ray_intersect(
        &self,
        ray: &Ray,
        t_min: Float,
        t_max: Float,
    ) -> Option<super::hittable::HitRecord> {
        match self {
            Primitive::Mesh(primitive) => primitive.ray_intersect(ray, t_min, t_max),
            Primitive::Sphere(primitive) => primitive.ray_intersect(ray, t_min, t_max),
            Primitive::MovingSphere(primitive) => primitive.ray_intersect(ray, t_min, t_max),
            Primitive::Rectangle(primitive) => primitive.ray_intersect(ray, t_min, t_max),
            Primitive::Cube(primitive) => primitive.ray_intersect(ray, t_min, t_max),
            Primitive::Instance(primitive) => primitive.ray_intersect(ray, t_min, t_max),
            Primitive::InstanceRot(primitive) => primitive.ray_intersect(ray, t_min, t_max),
            Primitive::Medium(primitive) => match primitive {
                Medium::Homogeneous(medium) => medium.ray_intersect(ray, t_min, t_max),
            },
        }
    }
    fn shadow_ray_intersect(&self, ray: &Ray, t_min: Float, t_max: Float) -> bool {
        match self {
            Primitive::Mesh(primitive) => primitive.shadow_ray_intersect(ray, t_min, t_max),
            Primitive::Sphere(primitive) => primitive.shadow_ray_intersect(ray, t_min, t_max),
            Primitive::MovingSphere(primitive) => primitive.shadow_ray_intersect(ray, t_min, t_max),
            Primitive::Rectangle(primitive) => primitive.shadow_ray_intersect(ray, t_min, t_max),
            Primitive::Cube(primitive) => primitive.shadow_ray_intersect(ray, t_min, t_max),
            Primitive::Instance(primitive) => primitive.shadow_ray_intersect(ray, t_min, t_max),
            Primitive::InstanceRot(primitive) => primitive.shadow_ray_intersect(ray, t_min, t_max),
            Primitive::Medium(primitive) => match primitive {
                Medium::Homogeneous(medium) => medium.shadow_ray_intersect(ray, t_min, t_max),
            },
        }
    }
    fn bbox(&self, time_start: Float, time_end: Float) -> Option<super::bbox::Bbox> {
        match self {
            Primitive::Mesh(primitive) => primitive.bbox(time_start, time_end),
            Primitive::Sphere(primitive) => primitive.bbox(time_start, time_end),
            Primitive::MovingSphere(primitive) => primitive.bbox(time_start, time_end),
            Primitive::Rectangle(primitive) => primitive.bbox(time_start, time_end),
            Primitive::Cube(primitive) => primitive.bbox(time_start, time_end),
            Primitive::Instance(primitive) => primitive.bbox(time_start, time_end),
            Primitive::InstanceRot(primitive) => primitive.bbox(time_start, time_end),
            Primitive::Medium(primitive) => match primitive {
                Medium::Homogeneous(medium) => medium.bbox(time_start, time_end),
            },
        }
    }

    fn is_emitter(&self) -> bool {
        match self {
            Primitive::Mesh(primitive) => primitive.is_emitter(),
            Primitive::Sphere(primitive) => primitive.is_emitter(),
            Primitive::MovingSphere(primitive) => primitive.is_emitter(),
            Primitive::Rectangle(primitive) => primitive.is_emitter(),
            Primitive::Cube(primitive) => primitive.is_emitter(),
            Primitive::Instance(primitive) => primitive.is_emitter(),
            Primitive::InstanceRot(primitive) => primitive.is_emitter(),
            Primitive::Medium(primitive) => match primitive {
                Medium::Homogeneous(medium) => medium.is_emitter(),
            },
        }
    }

    fn emitter(&self) -> &Option<Emitter> {
        match self {
            Primitive::Mesh(primitive) => primitive.emitter(),
            Primitive::Sphere(primitive) => primitive.emitter(),
            Primitive::MovingSphere(primitive) => primitive.emitter(),
            Primitive::Rectangle(primitive) => primitive.emitter(),
            Primitive::Cube(primitive) => primitive.emitter(),
            Primitive::Instance(primitive) => primitive.emitter(),
            Primitive::InstanceRot(primitive) => primitive.emitter(),
            Primitive::Medium(primitive) => match primitive {
                Medium::Homogeneous(medium) => medium.emitter(),
            },
        }
    }
}
