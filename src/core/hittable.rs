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
    pub bsdf: &'a Bsdf,
    pub front_face: bool,
}

impl<'a> HitRecord<'a> {
    pub fn new(t: Float, p: Point3f, n: Normal3f, bsdf: &'a Bsdf, front_face: bool) -> HitRecord {
        HitRecord {
            t,
            p,
            n,
            bsdf,
            front_face,
        }
    }

    // pub fn t(&self) -> Float {
    //     self.t
    // }

    // pub fn n(&self) -> &Point3f {
    //     &self.n
    // }
    // pub fn p(&self) -> &Point3f {
    //     &self.p
    // }

    // pub fn front_face(&self) -> bool {
    //     self.front_face
    // }

    // pub fn bsdf(&self) -> &'a Bsdf {
    //     &self.bsdf
    // }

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
            n = {:?} ]",
            self.t,
            self.p.as_slice(),
            self.n.as_slice()
        )
    }
}

pub trait Hittable: Display {
    /// A ray intersection with the hittable returning a complete record
    fn ray_intersect(&self, ray: &Ray, t_min: Float, t_max: Float) -> Option<HitRecord>;

    /// A shadow ray intersection returning just if there was any intersection
    /// without further information about where and on what
    fn shadow_ray_intersect(&self, ray: &Ray, t_min: Float, t_max: Float) -> bool;

    // returns the enclosing bbox of the hittable between time_start and time_end
    fn bbox(&self, time_start: Float, time_end: Float) -> Option<Bbox>;
}
