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
    mediums::{Homogeneous, Medium, MediumRef},
    ray::Ray,
    records::{EmitterDirectRecord, ItsRecord, ShapePositionSample},
    utils::{
        vector::{Color3f, Vector2f},
        Float, UInt,
    },
};

use std::sync::{atomic::Ordering, Arc};
use std::{fmt::Display, sync::atomic::AtomicU32};

/// Unique shape id
pub type ShapeId = UInt;
/// Primitive index inside a shape (non-unique)
pub type PrimIdx = usize;

/// A generic shape enum to store concrete types that implement the ShapePlugin trait
#[enum_dispatch(ShapePlugin)]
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
#[enum_dispatch(ShapePlugin)]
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

/// A trait that any shape in Taranaki has to implement.
#[enum_dispatch]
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

/**
 *  As long as all the ShapePlugin trait functions take self by immutable reference
 *  the implementations for both ShapeVariant and &ShapeVariant are the same.
 *  This macro considerably reduces the amount of code by duplicating the functions
 *  passed after the semicolon separator (e.g. impl_shape_plugin! {Cube; fn ... })
 *  into the by-value and by-ref implementations of the ShapePlugin trait.
 *  Note that if you need a mutable reference to a shape or consume a self you should probably not change
 *  the ShapePlugin interface but implement the function on the underlying type itself.
*/
#[macro_export]
macro_rules! impl_shape_plugin {
    (for $shapetype:ty ; $($content:tt)*) => {
        impl ShapePlugin for $shapetype {
            $($content)*
        }

        impl ShapePlugin for &$shapetype {
            $($content)*
        }
    };
}

impl Shape {
    /// Returns a unique shape id starting from 0
    pub fn gen_shape_id() -> ShapeId {
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        COUNTER.fetch_add(1, Ordering::Relaxed)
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
