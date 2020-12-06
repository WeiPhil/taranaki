pub mod cube;
pub mod instance;
pub mod instancerot;
pub mod movingsphere;
pub mod primitives;
pub mod rectangle;
pub mod sphere;
pub mod trianglemesh;

pub use self::{
    cube::Cube, instance::Instance, instancerot::InstanceRot, movingsphere::MovingSphere,
    rectangle::Rectangle, sphere::Sphere, trianglemesh::TriangleMesh,
};
use super::{bbox::Bbox3f, bsdfs::Bsdf, emitters::Emitter, mediums::Medium};
use crate::{
    mediums::MediumRef,
    utils::{
        frame::Frame,
        vector::{Point2f, Point3f, Vector3f},
        Float,
    },
};
use crate::{ray::Ray, utils::UInt};

use std::sync::atomic::Ordering;
use std::{fmt::Display, sync::atomic::AtomicU64};

/// Unique shape id
pub type ShapeId = UInt;
/// Primitive index inside a shape (non-unique)
pub type PrimIdx = usize;

/// An intersection record storing all the relevant information  representing the data at the intersection.
/// This should never outlive the bsdf it refers too
// #[derive(Clone)]
pub struct ItsRecord<'its> {
    /// The incident ray's direction (in local coordinates)
    pub wi: Vector3f,

    /// The distance travelled along a ray
    pub t: Float,

    /// The position in world coordinates of the intersection
    pub pos: Point3f,

    /// The geometric frame of the intersection using the true geometry normal
    pub geo_frame: Frame,

    /// The shading frame of the intersection with interpolated vertex normals
    pub sh_frame: Frame,

    /// The uv coordinate at the intersection
    pub uv: Point2f,

    /// A refernce to the BSDF at the intersection point
    pub bsdf: &'its Bsdf,

    /// A reference to the underlying shape if any
    pub shape: ShapeRef<'its>,
}

/// A generic shape enum to store concrete types that implement the ShapePlugin trait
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

/// A reference wrapper to a generic shape
#[derive(Debug)]
pub enum ShapeRef<'shape> {
    TriangleMesh(&'shape TriangleMesh),
    Sphere(&'shape Sphere),
    MovingSphere(&'shape MovingSphere),
    Rectangle(&'shape Rectangle),
    Cube(&'shape Cube),
    Instance(&'shape Instance),
    InstanceRot(&'shape InstanceRot),
    Medium(MediumRef<'shape>),
}

/// A trait that any shape should implement
pub trait ShapePlugin {
    /// Returns the underlying idxs ids
    fn get_num_primitives(&self) -> usize;

    /// Returns the unique shape id
    fn get_shape_id(&self) -> ShapeId;

    /// TEMPORARY BRUTEFORCE METHOD FOR SHAPE INTERSECTION IN VOLUMES
    fn ray_intersect_shape(&self, ray: &Ray, t_min: Float, t_max: Float) -> Option<ItsRecord>;

    /// A ray intersection with the hittable returning a complete record
    fn ray_intersect(
        &self,
        idx: PrimIdx, //> non-unique index inside the shape (triangle index for example)
        ray: &Ray,
        t_min: Float,
        t_max: Float,
    ) -> Option<ItsRecord>;

    /// A shadow ray intersection returning just if there was any intersection
    /// without further information about where and on what
    fn shadow_ray_intersect(&self, idx: PrimIdx, ray: &Ray, t_min: Float, t_max: Float) -> bool;

    /// returns the enclosing bbox of the hittable between time_start and time_end
    fn bbox(&self, idx: PrimIdx, time_start: Float, time_end: Float) -> Option<Bbox3f>;

    /// is this an emitter ?
    fn is_emitter(&self) -> bool;

    /// returns a reference to the associated emitter or None if none are associated
    fn emitter(&self) -> Option<&Emitter>;
}

/** Shape **/

impl Shape {
    /// Returns a unique shape id starting from 0
    pub fn gen_shape_id() -> ShapeId {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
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
            Shape::InstanceRot(shape) => shape.get_num_primitives(),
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
            Shape::InstanceRot(shape) => shape.get_shape_id(),
            Shape::Medium(shape) => match shape {
                Medium::Homogeneous(medium) => medium.get_shape_id(),
            },
        }
    }

    /// TEMPORARY BRUTEFORCE METHOD FOR SHAPE INTERSECTION IN VOLUMES
    #[inline]
    fn ray_intersect_shape(&self, ray: &Ray, t_min: Float, t_max: Float) -> Option<ItsRecord> {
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

    #[inline]
    fn ray_intersect(
        &self,
        idx: PrimIdx,
        ray: &Ray,
        t_min: Float,
        t_max: Float,
    ) -> Option<ItsRecord> {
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

    #[inline]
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

    #[inline]
    fn bbox(&self, idx: PrimIdx, time_start: Float, time_end: Float) -> Option<Bbox3f> {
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

    #[inline]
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

    #[inline]
    fn emitter(&self) -> Option<&Emitter> {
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
            ShapeRef::InstanceRot(shape) => shape.get_num_primitives(),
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
            ShapeRef::InstanceRot(shape) => shape.get_shape_id(),
            ShapeRef::Medium(shape) => match shape {
                MediumRef::Homogeneous(medium) => medium.get_shape_id(),
            },
        }
    }

    /// TEMPORARY BRUTEFORCE METHOD FOR SHAPE INTERSECTION IN VOLUMES
    #[inline]
    fn ray_intersect_shape(&self, ray: &Ray, t_min: Float, t_max: Float) -> Option<ItsRecord> {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.ray_intersect_shape(ray, t_min, t_max),
            ShapeRef::Sphere(shape) => shape.ray_intersect_shape(ray, t_min, t_max),
            ShapeRef::MovingSphere(shape) => shape.ray_intersect_shape(ray, t_min, t_max),
            ShapeRef::Rectangle(shape) => shape.ray_intersect_shape(ray, t_min, t_max),
            ShapeRef::Cube(shape) => shape.ray_intersect_shape(ray, t_min, t_max),
            ShapeRef::Instance(shape) => shape.ray_intersect_shape(ray, t_min, t_max),
            ShapeRef::InstanceRot(shape) => shape.ray_intersect_shape(ray, t_min, t_max),
            ShapeRef::Medium(shape) => match shape {
                MediumRef::Homogeneous(medium) => medium.ray_intersect_shape(ray, t_min, t_max),
            },
        }
    }

    #[inline]
    fn ray_intersect(
        &self,
        idx: PrimIdx,
        ray: &Ray,
        t_min: Float,
        t_max: Float,
    ) -> Option<ItsRecord> {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.ray_intersect(idx, ray, t_min, t_max),
            ShapeRef::Sphere(shape) => shape.ray_intersect(idx, ray, t_min, t_max),
            ShapeRef::MovingSphere(shape) => shape.ray_intersect(idx, ray, t_min, t_max),
            ShapeRef::Rectangle(shape) => shape.ray_intersect(idx, ray, t_min, t_max),
            ShapeRef::Cube(shape) => shape.ray_intersect(idx, ray, t_min, t_max),
            ShapeRef::Instance(shape) => shape.ray_intersect(idx, ray, t_min, t_max),
            ShapeRef::InstanceRot(shape) => shape.ray_intersect(idx, ray, t_min, t_max),
            ShapeRef::Medium(shape) => match shape {
                MediumRef::Homogeneous(medium) => medium.ray_intersect(idx, ray, t_min, t_max),
            },
        }
    }

    #[inline]
    fn shadow_ray_intersect(&self, idx: PrimIdx, ray: &Ray, t_min: Float, t_max: Float) -> bool {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.shadow_ray_intersect(idx, ray, t_min, t_max),
            ShapeRef::Sphere(shape) => shape.shadow_ray_intersect(idx, ray, t_min, t_max),
            ShapeRef::MovingSphere(shape) => shape.shadow_ray_intersect(idx, ray, t_min, t_max),
            ShapeRef::Rectangle(shape) => shape.shadow_ray_intersect(idx, ray, t_min, t_max),
            ShapeRef::Cube(shape) => shape.shadow_ray_intersect(idx, ray, t_min, t_max),
            ShapeRef::Instance(shape) => shape.shadow_ray_intersect(idx, ray, t_min, t_max),
            ShapeRef::InstanceRot(shape) => shape.shadow_ray_intersect(idx, ray, t_min, t_max),
            ShapeRef::Medium(shape) => match shape {
                MediumRef::Homogeneous(medium) => {
                    medium.shadow_ray_intersect(idx, ray, t_min, t_max)
                }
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
            ShapeRef::InstanceRot(shape) => shape.bbox(idx, time_start, time_end),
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
            ShapeRef::InstanceRot(shape) => shape.is_emitter(),
            ShapeRef::Medium(shape) => match shape {
                MediumRef::Homogeneous(medium) => medium.is_emitter(),
            },
        }
    }

    #[inline]
    fn emitter(&self) -> Option<&Emitter> {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.emitter(),
            ShapeRef::Sphere(shape) => shape.emitter(),
            ShapeRef::MovingSphere(shape) => shape.emitter(),
            ShapeRef::Rectangle(shape) => shape.emitter(),
            ShapeRef::Cube(shape) => shape.emitter(),
            ShapeRef::Instance(shape) => shape.emitter(),
            ShapeRef::InstanceRot(shape) => shape.emitter(),
            ShapeRef::Medium(shape) => match shape {
                MediumRef::Homogeneous(medium) => medium.emitter(),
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
                ShapeRef::InstanceRot(shape) => shape.to_string(),
                ShapeRef::Medium(shape) => match shape {
                    MediumRef::Homogeneous(medium) => medium.to_string(),
                },
            }
        )
    }
}

/** Intersection Record **/

/// An intersection record filled when tracing against the acceleration datastructure
impl<'its> ItsRecord<'its> {
    pub fn new(
        wi: Vector3f,
        t: Float,
        pos: Point3f,
        geo_frame: Frame,
        sh_frame: Frame,
        uv: Point2f,
        bsdf: &'its Bsdf,
        shape: ShapeRef<'its>,
    ) -> ItsRecord<'its> {
        ItsRecord {
            wi,
            t,
            pos,
            geo_frame,
            sh_frame,
            uv,
            bsdf,
            shape,
        }
    }
}

impl Display for ItsRecord<'_> {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "\nItsRecord [ wi = {}
            t = {}
            p = {:?} 
            geo_frame = {:?} 
            sh_frame = {:?} 
            uv = {:?},
            shape = {:?} ]",
            self.wi,
            self.t,
            self.pos.coords.as_slice(),
            self.geo_frame,
            self.sh_frame,
            self.uv.coords.as_slice(),
            self.shape,
        )
    }
}
