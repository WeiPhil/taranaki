use crate::{
    core::{bbox::Bbox, bsdfs::Bsdf, hittable::*, ray::Ray},
    utils::{vector::*, Float},
};
use std::{fmt::Display, sync::Arc};

pub struct Sphere {
    center: Point3f,
    radius: Float,
    bsdf: Arc<dyn Bsdf + std::marker::Sync + std::marker::Send>,
}

impl Sphere {
    pub fn new(
        center: Point3f,
        radius: Float,
        bsdf: Arc<dyn Bsdf + std::marker::Sync + std::marker::Send>,
    ) -> Sphere {
        Sphere {
            center,
            radius,
            bsdf,
        }
    }
}

impl Hittable for Sphere {
    fn ray_intersect(&self, ray: &Ray, t_min: Float, t_max: Float) -> Option<HitRecord> {
        let oc = ray.origin() - self.center;
        let a = ray.dir().norm_squared();
        // introducing 2h = b for optimization
        let half_b = oc.dot(ray.dir());
        let c = oc.dot(&oc) - self.radius * self.radius;
        let delta = half_b * half_b - a * c;

        if delta > 0.0 {
            let root = delta.sqrt();

            // the possible intersection on one side of the sphere
            let t = (-half_b - root) / a;
            if t < t_max && t > t_min {
                // an intersection occured
                let p = ray.at(t);
                let n = (p - self.center) / self.radius;
                let front_face = ray.dir().dot(&n) < 0.0;
                return Some(HitRecord::new(
                    t,
                    p,
                    if front_face { n } else { -n },
                    self.bsdf.clone(),
                    front_face,
                ));
            }

            // or the other side of the sphere
            let t = (-half_b + root) / a;
            if t < t_max && t > t_min {
                let p = ray.at(t);
                let n = (p - self.center) / self.radius;
                let front_face = ray.dir().dot(&n) < 0.0;
                return Some(HitRecord::new(
                    t,
                    p,
                    if front_face { n } else { -n },
                    self.bsdf.clone(),
                    front_face,
                ));
            }
        }
        return None;
    }

    fn shadow_ray_intersect(&self, ray: &Ray, t_min: Float, t_max: Float) -> bool {
        let oc = ray.origin() - self.center;
        let a = ray.dir().norm_squared();
        // introducing 2h = b for optimization
        let half_b = oc.dot(ray.dir());
        let c = oc.dot(&oc) - self.radius * self.radius;
        let delta = half_b * half_b - a * c;

        if delta > 0.0 {
            let root = delta.sqrt();

            // the possible intersection on one side of the sphere
            let t = (-half_b - root) / a;
            if t < t_max && t > t_min {
                return true;
            }

            // or the other side of the sphere
            let t = (-half_b + root) / a;
            if t < t_max && t > t_min {
                return true;
            }
        }
        return false;
    }

    fn bbox(&self, _time_start: Float, _time_end: Float) -> Option<Bbox> {
        Some(Bbox::new(
            self.center - Point3f::new(self.radius, self.radius, self.radius),
            self.center + Point3f::new(self.radius, self.radius, self.radius),
        ))
    }
}

/// Printing MovingSphere
impl Display for Sphere {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "Sphere [ center_start = {:?}
            radius = {} 
            bsdf = {}
            bbox = {} ]",
            self.center.as_slice(),
            self.radius,
            self.bsdf,
            self.bbox(0.0, 0.0).unwrap(),
        )
    }
}
