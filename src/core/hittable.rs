use super::{emitters::Emitter, shapes::PrimIdx};
use crate::core::{bbox::Bbox, bsdfs::Bsdf, ray::Ray};
use crate::utils::{vector::*, Float};
use std::fmt::Display;

/// A hitrecord representing the data at the intersection.
/// This should never outlive the bsdf it refers too
#[derive(Clone)]
pub struct HitRecord<'a> {
    pub t: Float,
    pub p: Point3f,
    pub n: Normal3f,
    pub uv: Point2f,
    pub bsdf: &'a Bsdf,
    pub front_face: bool,
    pub emitter: &'a Option<Emitter>,
}

impl<'a> HitRecord<'a> {
    pub fn new(
        t: Float,
        p: Point3f,
        n: Normal3f,
        uv: Point2f,
        bsdf: &'a Bsdf,
        front_face: bool,
        emitter: &'a Option<Emitter>,
    ) -> HitRecord<'a> {
        HitRecord {
            t,
            p,
            n,
            uv,
            bsdf,
            front_face,
            emitter,
        }
    }

    #[inline(always)]
    fn _set_face_normal(&mut self, ray: &Ray, outward_normal: Normal3f) {
        self.front_face = ray.dir().dot(&outward_normal) < 0.0;
        self.n = if self.front_face {
            outward_normal
        } else {
            -outward_normal
        };
    }
}

/// Printing HitRecord
impl<'a> Display for HitRecord<'a> {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "\nHitRecord [ t = {}
            p = {:?} 
            n = {:?} 
            uv = {:?},
            front_face = {},
            emitter= {:?} ]",
            self.t,
            self.p.as_slice(),
            self.n.as_slice(),
            self.uv.as_slice(),
            self.front_face,
            self.emitter,
        )
    }
}

pub trait Hittable: Display {
    /// A ray intersection with the hittable returning a complete record
    fn ray_intersect(
        &self,
        idx: PrimIdx, //> non-unique index inside the shape (triangle index for example)
        ray: &Ray,
        t_min: Float,
        t_max: Float,
    ) -> Option<HitRecord>;

    /// A shadow ray intersection returning just if there was any intersection
    /// without further information about where and on what
    fn shadow_ray_intersect(&self, idx: PrimIdx, ray: &Ray, t_min: Float, t_max: Float) -> bool;

    /// returns the enclosing bbox of the hittable between time_start and time_end
    fn bbox(&self, idx: PrimIdx, time_start: Float, time_end: Float) -> Option<Bbox>;

    /// is this an emitter ?
    fn is_emitter(&self) -> bool;

    /// returns a reference to the associated emitter or None if none are associated
    fn emitter(&self) -> &Option<Emitter>;
}
