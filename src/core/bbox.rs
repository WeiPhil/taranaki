use super::bsdfs::Diffuse;
use crate::core::{
    hittable::{HitRecord, Hittable},
    ray::Ray,
};
use crate::utils::{
    vector::{Color3f, Normal3f, Point3f},
    Float,
};
use std::{fmt::Display, sync::Arc};
/// An axis aligned bounding box defined by a min
#[derive(Clone, Debug, PartialEq)]
pub struct Bbox {
    min: Point3f,
    max: Point3f,
}

impl Bbox {
    pub fn new(min: Point3f, max: Point3f) -> Bbox {
        Bbox { min, max }
    }

    pub fn min(&self) -> &Point3f {
        &self.min
    }

    pub fn max(&self) -> &Point3f {
        &self.max
    }

    pub fn expand(&self, other: &Bbox) -> Bbox {
        Bbox::new(self.min.inf(&other.min), self.max.sup(&other.max))
    }
}

impl Hittable for Bbox {
    fn ray_intersect(&self, ray: &Ray, t_min: Float, t_max: Float) -> Option<HitRecord> {
        let mut t_min = t_min;
        let mut t_max = t_max;

        for axis in 0..3 {
            let inv_dir = 1.0 / ray.dir()[axis];

            let mut t0 = (self.min[axis] - ray.origin()[axis]) * inv_dir;
            let mut t1 = (self.max[axis] - ray.origin()[axis]) * inv_dir;

            if inv_dir < 0.0 {
                std::mem::swap(&mut t0, &mut t1);
            }

            t_min = if t0 > t_min { t0 } else { t_min };
            t_max = if t1 < t_max { t1 } else { t_max };

            if t_max <= t_min {
                return None;
            }
        }

        Some(HitRecord::new(
            0.0,
            Point3f::new(0.0, 0.0, 0.0),
            Normal3f::new(0.0, 0.0, 0.0),
            Arc::new(Diffuse::new(Color3f::new(0.0, 0.0, 0.0))),
            false,
        ))
    }

    fn shadow_ray_intersect(&self, ray: &Ray, t_min: Float, t_max: Float) -> bool {
        let mut t_min = t_min;
        let mut t_max = t_max;

        for axis in 0..3 {
            let inv_dir = 1.0 / ray.dir()[axis];

            let mut t0 = (self.min[axis] - ray.origin()[axis]) * inv_dir;
            let mut t1 = (self.max[axis] - ray.origin()[axis]) * inv_dir;
            if inv_dir < 0.0 {
                std::mem::swap(&mut t0, &mut t1);
            }

            t_min = if t0 > t_min { t0 } else { t_min };
            t_max = if t1 < t_max { t1 } else { t_max };

            if t_max <= t_min {
                return false;
            }
        }
        true
    }

    fn bbox(&self, _t_min: Float, _t_max: Float) -> Option<Bbox> {
        Some(self.clone())
    }
}

/// Printing rays
impl Display for Bbox {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "\nBbox [ min = {:?}
       max = {:?} ]",
            self.min.as_slice(),
            self.max.as_slice()
        )
    }
}

#[test]
fn bbox_creation() {
    let a = Bbox::new(Point3f::new(0.0, -50.0, 0.0), Point3f::new(1.0, 6.0, 1.0));
    let b = Bbox::new(Point3f::new(-2.0, -3.0, 10.0), Point3f::new(2.0, -2.0, 3.0));
    let expanded = Bbox::new(Point3f::new(-2.0, -50.0, 0.0), Point3f::new(2.0, 6.0, 3.0));

    assert_eq!(a.expand(&b), expanded);
}
