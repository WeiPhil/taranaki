pub mod cube;
pub mod instance;
pub mod instancerot;
pub mod movingsphere;
pub mod rectangle;
pub mod sphere;
pub mod trianglemesh;

pub mod primitives;

use super::{bbox::Bbox, emitters::Emitter, hittable::HitRecord, mediums::Medium};
use crate::utils::Float;
use crate::{
    core::{hittable::Hittable, ray::Ray},
    utils::UInt,
};
pub use cube::Cube;
pub use instance::Instance;
pub use instancerot::InstanceRot;
pub use movingsphere::MovingSphere;
pub use rectangle::Rectangle;
pub use sphere::Sphere;
pub use trianglemesh::TriangleMesh;

use std::sync::atomic::Ordering;
use std::{fmt::Display, sync::atomic::AtomicU64};

/// Unique shape id
pub type ShapeId = UInt;
/// Primitive index inside a shape (non-unique)
pub type PrimIdx = usize;
#[derive(Debug)]
pub enum Shape {
    TriangleMesh(TriangleMesh),
    Sphere(Sphere),
    MovingSphere(MovingSphere),
    Rectangle(Rectangle),
    Cube(Cube),
    Instance(Instance),
    InstanceRot(InstanceRot),
    Medium(Medium),
}

pub trait ShapePlugin {
    /// Returns the underlying idxs ids
    fn get_num_primitives(&self) -> usize;

    /// Returns the unique shape id
    fn get_shape_id(&self) -> ShapeId;

    /// TEMPORARY BRUTEFORCE METHOD FOR SHAPE INTERSECTION IN VOLUMES
    fn ray_intersect_shape(&self, ray: &Ray, t_min: Float, t_max: Float) -> Option<HitRecord>;
}

impl Shape {
    /// Returns a unique shape id
    pub fn gen_shape_id() -> ShapeId {
        static COUNTER: AtomicU64 = AtomicU64::new(1);
        COUNTER.fetch_add(1, Ordering::Relaxed)
    }
}

impl ShapePlugin for Shape {
    fn get_num_primitives(&self) -> usize {
        match self {
            Shape::TriangleMesh(shape) => shape.get_num_primitives(),
            Shape::Sphere(shape) => shape.get_num_primitives(),
            Shape::MovingSphere(shape) => shape.get_num_primitives(),
            Shape::Rectangle(shape) => shape.get_num_primitives(),
            Shape::Cube(shape) => shape.get_num_primitives(),
            Shape::Instance(shape) => shape.get_num_primitives(),
            Shape::InstanceRot(shape) => shape.get_num_primitives(),
            Shape::Medium(shape) => match shape {
                Medium::Homogeneous(medium) => medium.get_num_primitives(),
            },
        }
    }

    fn get_shape_id(&self) -> ShapeId {
        match self {
            Shape::TriangleMesh(shape) => shape.get_shape_id(),
            Shape::Sphere(shape) => shape.get_shape_id(),
            Shape::MovingSphere(shape) => shape.get_shape_id(),
            Shape::Rectangle(shape) => shape.get_shape_id(),
            Shape::Cube(shape) => shape.get_shape_id(),
            Shape::Instance(shape) => shape.get_shape_id(),
            Shape::InstanceRot(shape) => shape.get_shape_id(),
            Shape::Medium(shape) => match shape {
                Medium::Homogeneous(medium) => medium.get_shape_id(),
            },
        }
    }

    /// TEMPORARY BRUTEFORCE METHOD FOR SHAPE INTERSECTION IN VOLUMES
    fn ray_intersect_shape(&self, ray: &Ray, t_min: Float, t_max: Float) -> Option<HitRecord> {
        match self {
            Shape::TriangleMesh(shape) => shape.ray_intersect_shape(ray, t_min, t_max),
            Shape::Sphere(shape) => shape.ray_intersect_shape(ray, t_min, t_max),
            Shape::MovingSphere(shape) => shape.ray_intersect_shape(ray, t_min, t_max),
            Shape::Rectangle(shape) => shape.ray_intersect_shape(ray, t_min, t_max),
            Shape::Cube(shape) => shape.ray_intersect_shape(ray, t_min, t_max),
            Shape::Instance(shape) => shape.ray_intersect_shape(ray, t_min, t_max),
            Shape::InstanceRot(shape) => shape.ray_intersect_shape(ray, t_min, t_max),
            Shape::Medium(shape) => match shape {
                Medium::Homogeneous(medium) => medium.ray_intersect_shape(ray, t_min, t_max),
            },
        }
    }
}

impl Display for Shape {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "{}",
            match self {
                Shape::TriangleMesh(shape) => shape.to_string(),
                Shape::Sphere(shape) => shape.to_string(),
                Shape::MovingSphere(shape) => shape.to_string(),
                Shape::Rectangle(shape) => shape.to_string(),
                Shape::Cube(shape) => shape.to_string(),
                Shape::Instance(shape) => shape.to_string(),
                Shape::InstanceRot(shape) => shape.to_string(),
                Shape::Medium(shape) => match shape {
                    Medium::Homogeneous(medium) => medium.to_string(),
                },
            }
        )
    }
}

impl Hittable for Shape {
    fn ray_intersect(
        &self,
        idx: PrimIdx,
        ray: &Ray,
        t_min: Float,
        t_max: Float,
    ) -> Option<HitRecord> {
        match self {
            Shape::TriangleMesh(shape) => shape.ray_intersect(idx, ray, t_min, t_max),
            Shape::Sphere(shape) => shape.ray_intersect(idx, ray, t_min, t_max),
            Shape::MovingSphere(shape) => shape.ray_intersect(idx, ray, t_min, t_max),
            Shape::Rectangle(shape) => shape.ray_intersect(idx, ray, t_min, t_max),
            Shape::Cube(shape) => shape.ray_intersect(idx, ray, t_min, t_max),
            Shape::Instance(shape) => shape.ray_intersect(idx, ray, t_min, t_max),
            Shape::InstanceRot(shape) => shape.ray_intersect(idx, ray, t_min, t_max),
            Shape::Medium(shape) => match shape {
                Medium::Homogeneous(medium) => medium.ray_intersect(idx, ray, t_min, t_max),
            },
        }
    }
    fn shadow_ray_intersect(&self, idx: PrimIdx, ray: &Ray, t_min: Float, t_max: Float) -> bool {
        match self {
            Shape::TriangleMesh(shape) => shape.shadow_ray_intersect(idx, ray, t_min, t_max),
            Shape::Sphere(shape) => shape.shadow_ray_intersect(idx, ray, t_min, t_max),
            Shape::MovingSphere(shape) => shape.shadow_ray_intersect(idx, ray, t_min, t_max),
            Shape::Rectangle(shape) => shape.shadow_ray_intersect(idx, ray, t_min, t_max),
            Shape::Cube(shape) => shape.shadow_ray_intersect(idx, ray, t_min, t_max),
            Shape::Instance(shape) => shape.shadow_ray_intersect(idx, ray, t_min, t_max),
            Shape::InstanceRot(shape) => shape.shadow_ray_intersect(idx, ray, t_min, t_max),
            Shape::Medium(shape) => match shape {
                Medium::Homogeneous(medium) => medium.shadow_ray_intersect(idx, ray, t_min, t_max),
            },
        }
    }
    fn bbox(&self, idx: PrimIdx, time_start: Float, time_end: Float) -> Option<Bbox> {
        match self {
            Shape::TriangleMesh(shape) => shape.bbox(idx, time_start, time_end),
            Shape::Sphere(shape) => shape.bbox(idx, time_start, time_end),
            Shape::MovingSphere(shape) => shape.bbox(idx, time_start, time_end),
            Shape::Rectangle(shape) => shape.bbox(idx, time_start, time_end),
            Shape::Cube(shape) => shape.bbox(idx, time_start, time_end),
            Shape::Instance(shape) => shape.bbox(idx, time_start, time_end),
            Shape::InstanceRot(shape) => shape.bbox(idx, time_start, time_end),
            Shape::Medium(shape) => match shape {
                Medium::Homogeneous(medium) => medium.bbox(idx, time_start, time_end),
            },
        }
    }

    fn is_emitter(&self) -> bool {
        match self {
            Shape::TriangleMesh(shape) => shape.is_emitter(),
            Shape::Sphere(shape) => shape.is_emitter(),
            Shape::MovingSphere(shape) => shape.is_emitter(),
            Shape::Rectangle(shape) => shape.is_emitter(),
            Shape::Cube(shape) => shape.is_emitter(),
            Shape::Instance(shape) => shape.is_emitter(),
            Shape::InstanceRot(shape) => shape.is_emitter(),
            Shape::Medium(shape) => match shape {
                Medium::Homogeneous(medium) => medium.is_emitter(),
            },
        }
    }

    fn emitter(&self) -> &Option<Emitter> {
        match self {
            Shape::TriangleMesh(shape) => shape.emitter(),
            Shape::Sphere(shape) => shape.emitter(),
            Shape::MovingSphere(shape) => shape.emitter(),
            Shape::Rectangle(shape) => shape.emitter(),
            Shape::Cube(shape) => shape.emitter(),
            Shape::Instance(shape) => shape.emitter(),
            Shape::InstanceRot(shape) => shape.emitter(),
            Shape::Medium(shape) => match shape {
                Medium::Homogeneous(medium) => medium.emitter(),
            },
        }
    }
}
