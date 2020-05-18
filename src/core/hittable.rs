use super::primitives::Primitive;
use crate::core::{bsdfs::Bsdf, ray::Ray};
use crate::utils::{vector::*, Float};
use std::{fmt::Display, sync::Arc};

pub struct HitRecord {
    t: Float,
    p: Point3f,
    n: Normal3f,
    bsdf: Arc<dyn Bsdf + std::marker::Sync + std::marker::Send>,
    front_face: bool,
}

impl HitRecord {
    pub fn new(
        t: Float,
        p: Point3f,
        n: Normal3f,
        bsdf: Arc<dyn Bsdf + std::marker::Sync + std::marker::Send>,
        front_face: bool,
    ) -> HitRecord {
        HitRecord {
            t,
            p,
            n,
            bsdf,
            front_face,
        }
    }

    pub fn n(&self) -> &Point3f {
        &self.n
    }
    pub fn p(&self) -> &Point3f {
        &self.p
    }

    pub fn front_face(&self) -> bool {
        self.front_face
    }

    pub fn bsdf(&self) -> &Arc<dyn Bsdf + std::marker::Sync + std::marker::Send> {
        &self.bsdf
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
impl Display for HitRecord {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "HitRecord [ t = {}
            p = {} 
            n = {} ]",
            self.t, self.p, self.n
        )
    }
}

pub trait Hittable {
    fn ray_intersect(&self, ray: &Ray, t_min: Float, t_max: Float) -> Option<HitRecord>;
}

pub struct HittableList(pub Vec<Primitive>);

impl Hittable for HittableList {
    fn ray_intersect(&self, ray: &Ray, t_min: Float, t_max: Float) -> Option<HitRecord> {
        let mut intersection = None;
        let mut closest_so_far = t_max;
        for object in self.0.iter() {
            match object {
                Primitive::Sphere(sphere) => {
                    if let Some(temp_rec) = sphere.ray_intersect(&ray, t_min, closest_so_far) {
                        closest_so_far = temp_rec.t;
                        intersection = Some(temp_rec);
                    }
                }
            }
        }
        intersection
    }
}
