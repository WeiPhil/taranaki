pub mod cube;
pub mod instance;
pub mod movingsphere;
pub mod rectangle;
pub mod sphere;
pub mod trianglemesh;

pub use self::{
    cube::*, instance::Instance, movingsphere::*, rectangle::*, sphere::*, trianglemesh::*,
};

use crate::{
    bbox::Bbox3f,
    emitters::Emitter,
    gen_enum_config,
    mediums::Medium,
    mediums::MediumRef,
    ray::Ray,
    records::{EmitterDirectRecord, ItsRecord, ShapePositionSample},
    utils::{
        vector::{Color3f, Vector2f},
        Float, UInt,
    },
};

use std::{fmt::Display, ops::DerefMut, sync::atomic::AtomicU32};
use std::{
    ops::Deref,
    sync::{atomic::Ordering, Arc},
};

/// Unique shape id
pub type ShapeId = UInt;
/// Primitive index inside a shape (non-unique)
pub type PrimIdx = usize;

/// A generic shape enum to store concrete types that implement the ShapePlugin trait
#[derive(Debug)]
pub enum Shape {
    TriangleMesh(TriangleMesh),
    Sphere(Sphere),
    MovingSphere(MovingSphere),
    Rectangle(Rectangle),
    Cube(Cube),
    Instance(Instance),
    Medium(Medium),
}

gen_enum_config!(ShapeConfig for Shape, {
    TriangleMesh as "obj" : TriangleMeshConfig,
    Rectangle as "rectangle" : RectangleConfig,
    Cube as "cube" : CubeConfig,
    Sphere as "sphere" : SphereConfig,
    MovingSphere as "moving_sphere" : MovingSphereConfig,
});

/// A reference wrapper to a generic shape
#[derive(Debug)]
pub enum ShapeRef<'shape> {
    TriangleMesh(&'shape TriangleMesh),
    Sphere(&'shape Sphere),
    MovingSphere(&'shape MovingSphere),
    Rectangle(&'shape Rectangle),
    Cube(&'shape Cube),
    Instance(&'shape Instance),
    Medium(MediumRef<'shape>),
}

/// A trait that any shape should implement
pub trait ShapePlugin {
    /// Returns the underlying idxs ids
    fn get_num_primitives(&self) -> usize;

    /// Returns the unique shape id
    fn get_shape_id(&self) -> ShapeId;

    /// TEMPORARY BRUTEFORCE METHOD FOR SHAPE INTERSECTION IN VOLUMES
    fn ray_intersect_shape(&self, ray: &Ray) -> Option<ItsRecord>;

    /// A ray intersection with the hittable returning a complete record
    fn ray_intersect(
        &self,
        idx: PrimIdx, //> non-unique index inside the shape (triangle index for example)
        ray: &Ray,
    ) -> Option<ItsRecord>;

    /// A shadow ray intersection returning just if there was any intersection
    /// without further information about where and on what
    fn shadow_ray_intersect(&self, idx: PrimIdx, ray: &Ray) -> bool;

    /// Returns the enclosing bbox of the hittable between time_start and time_end
    fn bbox(&self, idx: PrimIdx, time_start: Float, time_end: Float) -> Option<Bbox3f>;

    /// Is this an emitter ?
    fn is_emitter(&self) -> bool;

    /// Returns a reference to the associated emitter or None if none are associated
    fn emitter(&self) -> Option<&Arc<Emitter>>;

    /// Sets the associated emitter for this shape
    fn set_emitter(&mut self, emitter: Arc<Emitter>);

    /// Returns the inverse of the total surface area of the shape
    fn inverse_area(&self) -> Float;

    /// Returns the total surface area of the shape
    fn area(&self) -> Float;

    /**** Sampling logic *****/

    /** Uniformly samples a position on the shape and returns the sampled position,
     *  the associated shading normal and the probability of sampling that position.
     */
    fn sample_position(&self, sample: Vector2f) -> ShapePositionSample;

    /// Returns the probability of sampling the position given by the ShapePositionSample, fills it and returns the pdf
    fn pdf_position(&self, pos_sample: &mut ShapePositionSample) -> Float;

    /// Samples the direct illumination for emitter shapes
    fn sample_direct(
        &self,
        emit_direct_rec: &mut EmitterDirectRecord,
        sample: Vector2f,
    ) -> (Color3f, Float);

    /// Returns the probability of sampling the direct illumination on emitter shapes
    fn pdf_direct(&self, emit_direct_rec: &EmitterDirectRecord) -> Float;
}

/** Shape **/

impl Shape {
    /// Returns a unique shape id starting from 0
    pub fn gen_shape_id() -> ShapeId {
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        COUNTER.fetch_add(1, Ordering::Relaxed)
    }
}

impl ShapePlugin for Shape {
    #[inline]
    fn get_num_primitives(&self) -> usize {
        match self {
            Shape::TriangleMesh(shape) => shape.get_num_primitives(),
            Shape::Sphere(shape) => shape.get_num_primitives(),
            Shape::MovingSphere(shape) => shape.get_num_primitives(),
            Shape::Rectangle(shape) => shape.get_num_primitives(),
            Shape::Cube(shape) => shape.get_num_primitives(),
            Shape::Instance(shape) => shape.get_num_primitives(),
            Shape::Medium(shape) => match shape {
                Medium::Homogeneous(medium) => medium.get_num_primitives(),
            },
        }
    }

    #[inline]
    fn get_shape_id(&self) -> ShapeId {
        match self {
            Shape::TriangleMesh(shape) => shape.get_shape_id(),
            Shape::Sphere(shape) => shape.get_shape_id(),
            Shape::MovingSphere(shape) => shape.get_shape_id(),
            Shape::Rectangle(shape) => shape.get_shape_id(),
            Shape::Cube(shape) => shape.get_shape_id(),
            Shape::Instance(shape) => shape.get_shape_id(),
            Shape::Medium(shape) => match shape {
                Medium::Homogeneous(medium) => medium.get_shape_id(),
            },
        }
    }

    /// TEMPORARY BRUTEFORCE METHOD FOR SHAPE INTERSECTION IN VOLUMES
    #[inline]
    fn ray_intersect_shape(&self, ray: &Ray) -> Option<ItsRecord> {
        match self {
            Shape::TriangleMesh(shape) => shape.ray_intersect_shape(ray),
            Shape::Sphere(shape) => shape.ray_intersect_shape(ray),
            Shape::MovingSphere(shape) => shape.ray_intersect_shape(ray),
            Shape::Rectangle(shape) => shape.ray_intersect_shape(ray),
            Shape::Cube(shape) => shape.ray_intersect_shape(ray),
            Shape::Instance(shape) => shape.ray_intersect_shape(ray),
            Shape::Medium(shape) => match shape {
                Medium::Homogeneous(medium) => medium.ray_intersect_shape(ray),
            },
        }
    }

    #[inline]
    fn ray_intersect(&self, idx: PrimIdx, ray: &Ray) -> Option<ItsRecord> {
        match self {
            Shape::TriangleMesh(shape) => shape.ray_intersect(idx, ray),
            Shape::Sphere(shape) => shape.ray_intersect(idx, ray),
            Shape::MovingSphere(shape) => shape.ray_intersect(idx, ray),
            Shape::Rectangle(shape) => shape.ray_intersect(idx, ray),
            Shape::Cube(shape) => shape.ray_intersect(idx, ray),
            Shape::Instance(shape) => shape.ray_intersect(idx, ray),
            Shape::Medium(shape) => match shape {
                Medium::Homogeneous(medium) => medium.ray_intersect(idx, ray),
            },
        }
    }

    #[inline]
    fn shadow_ray_intersect(&self, idx: PrimIdx, ray: &Ray) -> bool {
        match self {
            Shape::TriangleMesh(shape) => shape.shadow_ray_intersect(idx, ray),
            Shape::Sphere(shape) => shape.shadow_ray_intersect(idx, ray),
            Shape::MovingSphere(shape) => shape.shadow_ray_intersect(idx, ray),
            Shape::Rectangle(shape) => shape.shadow_ray_intersect(idx, ray),
            Shape::Cube(shape) => shape.shadow_ray_intersect(idx, ray),
            Shape::Instance(shape) => shape.shadow_ray_intersect(idx, ray),
            Shape::Medium(shape) => match shape {
                Medium::Homogeneous(medium) => medium.shadow_ray_intersect(idx, ray),
            },
        }
    }

    #[inline]
    fn bbox(&self, idx: PrimIdx, time_start: Float, time_end: Float) -> Option<Bbox3f> {
        match self {
            Shape::TriangleMesh(shape) => shape.bbox(idx, time_start, time_end),
            Shape::Sphere(shape) => shape.bbox(idx, time_start, time_end),
            Shape::MovingSphere(shape) => shape.bbox(idx, time_start, time_end),
            Shape::Rectangle(shape) => shape.bbox(idx, time_start, time_end),
            Shape::Cube(shape) => shape.bbox(idx, time_start, time_end),
            Shape::Instance(shape) => shape.bbox(idx, time_start, time_end),
            Shape::Medium(shape) => match shape {
                Medium::Homogeneous(medium) => medium.bbox(idx, time_start, time_end),
            },
        }
    }

    #[inline]
    fn is_emitter(&self) -> bool {
        match self {
            Shape::TriangleMesh(shape) => shape.is_emitter(),
            Shape::Sphere(shape) => shape.is_emitter(),
            Shape::MovingSphere(shape) => shape.is_emitter(),
            Shape::Rectangle(shape) => shape.is_emitter(),
            Shape::Cube(shape) => shape.is_emitter(),
            Shape::Instance(shape) => shape.is_emitter(),
            Shape::Medium(shape) => match shape {
                Medium::Homogeneous(medium) => medium.is_emitter(),
            },
        }
    }

    #[inline]
    fn emitter(&self) -> Option<&Arc<Emitter>> {
        match self {
            Shape::TriangleMesh(shape) => shape.emitter(),
            Shape::Sphere(shape) => shape.emitter(),
            Shape::MovingSphere(shape) => shape.emitter(),
            Shape::Rectangle(shape) => shape.emitter(),
            Shape::Cube(shape) => shape.emitter(),
            Shape::Instance(shape) => shape.emitter(),
            Shape::Medium(shape) => match shape {
                Medium::Homogeneous(medium) => medium.emitter(),
            },
        }
    }

    #[inline]
    fn set_emitter(&mut self, emitter: Arc<Emitter>) {
        match self {
            Shape::TriangleMesh(shape) => shape.set_emitter(emitter),
            Shape::Sphere(shape) => shape.set_emitter(emitter),
            Shape::MovingSphere(shape) => shape.set_emitter(emitter),
            Shape::Rectangle(shape) => shape.set_emitter(emitter),
            Shape::Cube(shape) => shape.set_emitter(emitter),
            Shape::Instance(shape) => shape.set_emitter(emitter),
            Shape::Medium(shape) => match shape {
                Medium::Homogeneous(medium) => medium.set_emitter(emitter),
            },
        }
    }

    #[inline]
    fn inverse_area(&self) -> Float {
        match self {
            Shape::TriangleMesh(shape) => shape.inverse_area(),
            Shape::Sphere(shape) => shape.inverse_area(),
            Shape::MovingSphere(shape) => shape.inverse_area(),
            Shape::Rectangle(shape) => shape.inverse_area(),
            Shape::Cube(shape) => shape.inverse_area(),
            Shape::Instance(shape) => shape.inverse_area(),
            Shape::Medium(shape) => match shape {
                Medium::Homogeneous(medium) => medium.inverse_area(),
            },
        }
    }

    #[inline]
    fn area(&self) -> Float {
        match self {
            Shape::TriangleMesh(shape) => shape.area(),
            Shape::Sphere(shape) => shape.area(),
            Shape::MovingSphere(shape) => shape.area(),
            Shape::Rectangle(shape) => shape.area(),
            Shape::Cube(shape) => shape.area(),
            Shape::Instance(shape) => shape.area(),
            Shape::Medium(shape) => match shape {
                Medium::Homogeneous(medium) => medium.area(),
            },
        }
    }

    #[inline]
    fn sample_position(&self, sample: Vector2f) -> ShapePositionSample {
        match self {
            Shape::TriangleMesh(shape) => shape.sample_position(sample),
            Shape::Sphere(shape) => shape.sample_position(sample),
            Shape::MovingSphere(shape) => shape.sample_position(sample),
            Shape::Rectangle(shape) => shape.sample_position(sample),
            Shape::Cube(shape) => shape.sample_position(sample),
            Shape::Instance(shape) => shape.sample_position(sample),
            Shape::Medium(shape) => match shape {
                Medium::Homogeneous(medium) => medium.sample_position(sample),
            },
        }
    }

    #[inline]
    fn pdf_position(&self, pos_sample: &mut ShapePositionSample) -> Float {
        match self {
            Shape::TriangleMesh(shape) => shape.pdf_position(pos_sample),
            Shape::Sphere(shape) => shape.pdf_position(pos_sample),
            Shape::MovingSphere(shape) => shape.pdf_position(pos_sample),
            Shape::Rectangle(shape) => shape.pdf_position(pos_sample),
            Shape::Cube(shape) => shape.pdf_position(pos_sample),
            Shape::Instance(shape) => shape.pdf_position(pos_sample),
            Shape::Medium(shape) => match shape {
                Medium::Homogeneous(medium) => medium.pdf_position(pos_sample),
            },
        }
    }

    #[inline]
    fn sample_direct(
        &self,
        emit_direct_rec: &mut EmitterDirectRecord,
        sample: Vector2f,
    ) -> (Color3f, Float) {
        match self {
            Shape::TriangleMesh(shape) => shape.sample_direct(emit_direct_rec, sample),
            Shape::Sphere(shape) => shape.sample_direct(emit_direct_rec, sample),
            Shape::MovingSphere(shape) => shape.sample_direct(emit_direct_rec, sample),
            Shape::Rectangle(shape) => shape.sample_direct(emit_direct_rec, sample),
            Shape::Cube(shape) => shape.sample_direct(emit_direct_rec, sample),
            Shape::Instance(shape) => shape.sample_direct(emit_direct_rec, sample),
            Shape::Medium(shape) => match shape {
                Medium::Homogeneous(medium) => medium.sample_direct(emit_direct_rec, sample),
            },
        }
    }

    #[inline]
    fn pdf_direct(&self, emit_direct_rec: &EmitterDirectRecord) -> Float {
        match self {
            Shape::TriangleMesh(shape) => shape.pdf_direct(emit_direct_rec),
            Shape::Sphere(shape) => shape.pdf_direct(emit_direct_rec),
            Shape::MovingSphere(shape) => shape.pdf_direct(emit_direct_rec),
            Shape::Rectangle(shape) => shape.pdf_direct(emit_direct_rec),
            Shape::Cube(shape) => shape.pdf_direct(emit_direct_rec),
            Shape::Instance(shape) => shape.pdf_direct(emit_direct_rec),
            Shape::Medium(shape) => match shape {
                Medium::Homogeneous(medium) => medium.pdf_direct(emit_direct_rec),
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
                Shape::Medium(shape) => match shape {
                    Medium::Homogeneous(medium) => medium.to_string(),
                },
            }
        )
    }
}

impl ShapePlugin for ShapeRef<'_> {
    #[inline]
    fn get_num_primitives(&self) -> usize {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.get_num_primitives(),
            ShapeRef::Sphere(shape) => shape.get_num_primitives(),
            ShapeRef::MovingSphere(shape) => shape.get_num_primitives(),
            ShapeRef::Rectangle(shape) => shape.get_num_primitives(),
            ShapeRef::Cube(shape) => shape.get_num_primitives(),
            ShapeRef::Instance(shape) => shape.get_num_primitives(),
            ShapeRef::Medium(shape) => match shape {
                MediumRef::Homogeneous(medium) => medium.get_num_primitives(),
            },
        }
    }

    #[inline]
    fn get_shape_id(&self) -> ShapeId {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.get_shape_id(),
            ShapeRef::Sphere(shape) => shape.get_shape_id(),
            ShapeRef::MovingSphere(shape) => shape.get_shape_id(),
            ShapeRef::Rectangle(shape) => shape.get_shape_id(),
            ShapeRef::Cube(shape) => shape.get_shape_id(),
            ShapeRef::Instance(shape) => shape.get_shape_id(),
            ShapeRef::Medium(shape) => match shape {
                MediumRef::Homogeneous(medium) => medium.get_shape_id(),
            },
        }
    }

    /// TEMPORARY BRUTEFORCE METHOD FOR SHAPE INTERSECTION IN VOLUMES
    #[inline]
    fn ray_intersect_shape(&self, ray: &Ray) -> Option<ItsRecord> {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.ray_intersect_shape(ray),
            ShapeRef::Sphere(shape) => shape.ray_intersect_shape(ray),
            ShapeRef::MovingSphere(shape) => shape.ray_intersect_shape(ray),
            ShapeRef::Rectangle(shape) => shape.ray_intersect_shape(ray),
            ShapeRef::Cube(shape) => shape.ray_intersect_shape(ray),
            ShapeRef::Instance(shape) => shape.ray_intersect_shape(ray),
            ShapeRef::Medium(shape) => match shape {
                MediumRef::Homogeneous(medium) => medium.ray_intersect_shape(ray),
            },
        }
    }

    #[inline]
    fn ray_intersect(&self, idx: PrimIdx, ray: &Ray) -> Option<ItsRecord> {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.ray_intersect(idx, ray),
            ShapeRef::Sphere(shape) => shape.ray_intersect(idx, ray),
            ShapeRef::MovingSphere(shape) => shape.ray_intersect(idx, ray),
            ShapeRef::Rectangle(shape) => shape.ray_intersect(idx, ray),
            ShapeRef::Cube(shape) => shape.ray_intersect(idx, ray),
            ShapeRef::Instance(shape) => shape.ray_intersect(idx, ray),
            ShapeRef::Medium(shape) => match shape {
                MediumRef::Homogeneous(medium) => medium.ray_intersect(idx, ray),
            },
        }
    }

    #[inline]
    fn shadow_ray_intersect(&self, idx: PrimIdx, ray: &Ray) -> bool {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.shadow_ray_intersect(idx, ray),
            ShapeRef::Sphere(shape) => shape.shadow_ray_intersect(idx, ray),
            ShapeRef::MovingSphere(shape) => shape.shadow_ray_intersect(idx, ray),
            ShapeRef::Rectangle(shape) => shape.shadow_ray_intersect(idx, ray),
            ShapeRef::Cube(shape) => shape.shadow_ray_intersect(idx, ray),
            ShapeRef::Instance(shape) => shape.shadow_ray_intersect(idx, ray),
            ShapeRef::Medium(shape) => match shape {
                MediumRef::Homogeneous(medium) => medium.shadow_ray_intersect(idx, ray),
            },
        }
    }

    #[inline]
    fn bbox(&self, idx: PrimIdx, time_start: Float, time_end: Float) -> Option<Bbox3f> {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.bbox(idx, time_start, time_end),
            ShapeRef::Sphere(shape) => shape.bbox(idx, time_start, time_end),
            ShapeRef::MovingSphere(shape) => shape.bbox(idx, time_start, time_end),
            ShapeRef::Rectangle(shape) => shape.bbox(idx, time_start, time_end),
            ShapeRef::Cube(shape) => shape.bbox(idx, time_start, time_end),
            ShapeRef::Instance(shape) => shape.bbox(idx, time_start, time_end),
            ShapeRef::Medium(shape) => match shape {
                MediumRef::Homogeneous(medium) => medium.bbox(idx, time_start, time_end),
            },
        }
    }

    #[inline]
    fn is_emitter(&self) -> bool {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.is_emitter(),
            ShapeRef::Sphere(shape) => shape.is_emitter(),
            ShapeRef::MovingSphere(shape) => shape.is_emitter(),
            ShapeRef::Rectangle(shape) => shape.is_emitter(),
            ShapeRef::Cube(shape) => shape.is_emitter(),
            ShapeRef::Instance(shape) => shape.is_emitter(),
            ShapeRef::Medium(shape) => match shape {
                MediumRef::Homogeneous(medium) => medium.is_emitter(),
            },
        }
    }

    #[inline]
    fn emitter(&self) -> Option<&Arc<Emitter>> {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.emitter(),
            ShapeRef::Sphere(shape) => shape.emitter(),
            ShapeRef::MovingSphere(shape) => shape.emitter(),
            ShapeRef::Rectangle(shape) => shape.emitter(),
            ShapeRef::Cube(shape) => shape.emitter(),
            ShapeRef::Instance(shape) => shape.emitter(),
            ShapeRef::Medium(shape) => match shape {
                MediumRef::Homogeneous(medium) => medium.emitter(),
            },
        }
    }

    #[inline]
    fn set_emitter(&mut self, emitter: Arc<Emitter>) {
        // match self {
        //     ShapeRef::TriangleMesh(shape) => shape.set_emitter(emitter),
        //     ShapeRef::Sphere(shape) => shape.set_emitter(emitter),
        //     ShapeRef::MovingSphere(shape) => shape.set_emitter(emitter),
        //     ShapeRef::Rectangle(shape) => shape.set_emitter(emitter),
        //     ShapeRef::Cube(shape) => shape.set_emitter(emitter),
        //     ShapeRef::Instance(shape) => shape.set_emitter(emitter),
        //     ShapeRef::Medium(shape) => match shape {
        //         MediumRef::Homogeneous(medium) => medium.set_emitter(emitter),
        //     },
        // }
        panic!("Emitters can't be associated through a ShapeRef")
    }

    #[inline]
    fn inverse_area(&self) -> Float {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.inverse_area(),
            ShapeRef::Sphere(shape) => shape.inverse_area(),
            ShapeRef::MovingSphere(shape) => shape.inverse_area(),
            ShapeRef::Rectangle(shape) => shape.inverse_area(),
            ShapeRef::Cube(shape) => shape.inverse_area(),
            ShapeRef::Instance(shape) => shape.inverse_area(),
            ShapeRef::Medium(shape) => match shape {
                MediumRef::Homogeneous(medium) => medium.inverse_area(),
            },
        }
    }

    #[inline]
    fn area(&self) -> Float {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.area(),
            ShapeRef::Sphere(shape) => shape.area(),
            ShapeRef::MovingSphere(shape) => shape.area(),
            ShapeRef::Rectangle(shape) => shape.area(),
            ShapeRef::Cube(shape) => shape.area(),
            ShapeRef::Instance(shape) => shape.area(),
            ShapeRef::Medium(shape) => match shape {
                MediumRef::Homogeneous(medium) => medium.area(),
            },
        }
    }

    #[inline]
    fn sample_position(&self, sample: Vector2f) -> ShapePositionSample {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.sample_position(sample),
            ShapeRef::Sphere(shape) => shape.sample_position(sample),
            ShapeRef::MovingSphere(shape) => shape.sample_position(sample),
            ShapeRef::Rectangle(shape) => shape.sample_position(sample),
            ShapeRef::Cube(shape) => shape.sample_position(sample),
            ShapeRef::Instance(shape) => shape.sample_position(sample),
            ShapeRef::Medium(shape) => match shape {
                MediumRef::Homogeneous(medium) => medium.sample_position(sample),
            },
        }
    }

    #[inline]
    fn pdf_position(&self, pos_sample: &mut ShapePositionSample) -> Float {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.pdf_position(pos_sample),
            ShapeRef::Sphere(shape) => shape.pdf_position(pos_sample),
            ShapeRef::MovingSphere(shape) => shape.pdf_position(pos_sample),
            ShapeRef::Rectangle(shape) => shape.pdf_position(pos_sample),
            ShapeRef::Cube(shape) => shape.pdf_position(pos_sample),
            ShapeRef::Instance(shape) => shape.pdf_position(pos_sample),
            ShapeRef::Medium(shape) => match shape {
                MediumRef::Homogeneous(medium) => medium.pdf_position(pos_sample),
            },
        }
    }

    #[inline]
    fn sample_direct(
        &self,
        emit_direct_rec: &mut EmitterDirectRecord,
        sample: Vector2f,
    ) -> (Color3f, Float) {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.sample_direct(emit_direct_rec, sample),
            ShapeRef::Sphere(shape) => shape.sample_direct(emit_direct_rec, sample),
            ShapeRef::MovingSphere(shape) => shape.sample_direct(emit_direct_rec, sample),
            ShapeRef::Rectangle(shape) => shape.sample_direct(emit_direct_rec, sample),
            ShapeRef::Cube(shape) => shape.sample_direct(emit_direct_rec, sample),
            ShapeRef::Instance(shape) => shape.sample_direct(emit_direct_rec, sample),
            ShapeRef::Medium(shape) => match shape {
                MediumRef::Homogeneous(medium) => medium.sample_direct(emit_direct_rec, sample),
            },
        }
    }

    #[inline]
    fn pdf_direct(&self, emit_direct_rec: &EmitterDirectRecord) -> Float {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.pdf_direct(emit_direct_rec),
            ShapeRef::Sphere(shape) => shape.pdf_direct(emit_direct_rec),
            ShapeRef::MovingSphere(shape) => shape.pdf_direct(emit_direct_rec),
            ShapeRef::Rectangle(shape) => shape.pdf_direct(emit_direct_rec),
            ShapeRef::Cube(shape) => shape.pdf_direct(emit_direct_rec),
            ShapeRef::Instance(shape) => shape.pdf_direct(emit_direct_rec),
            ShapeRef::Medium(shape) => match shape {
                MediumRef::Homogeneous(medium) => medium.pdf_direct(emit_direct_rec),
            },
        }
    }
}

impl Display for ShapeRef<'_> {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "{}",
            match self {
                ShapeRef::TriangleMesh(shape) => shape.to_string(),
                ShapeRef::Sphere(shape) => shape.to_string(),
                ShapeRef::MovingSphere(shape) => shape.to_string(),
                ShapeRef::Rectangle(shape) => shape.to_string(),
                ShapeRef::Cube(shape) => shape.to_string(),
                ShapeRef::Instance(shape) => shape.to_string(),
                ShapeRef::Medium(shape) => match shape {
                    MediumRef::Homogeneous(medium) => medium.to_string(),
                },
            }
        )
    }
}
