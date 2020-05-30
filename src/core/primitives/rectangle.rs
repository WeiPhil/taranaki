use crate::{
    core::{
        bbox::Bbox,
        bsdfs::{Bsdf, Diffuse},
        emitters::Emitter,
        hittable::*,
        ray::Ray,
    },
    utils::{vector::*, Float},
};
use std::{fmt::Display, sync::Arc};

/// A z axis aligned rectangle
pub struct Rectangle {
    x_coords: Point2f,
    y_coords: Point2f,
    z: Float,
    bsdf: Arc<Bsdf>,
    emitter: Option<Emitter>,
}

impl Rectangle {
    pub fn new(x_coords: Point2f, y_coords: Point2f, z: Float, bsdf: Arc<Bsdf>) -> Rectangle {
        Rectangle {
            x_coords,
            y_coords,
            z,
            bsdf,
            emitter: None,
        }
    }

    pub fn new_as_emitter(
        x_coords: Point2f,
        y_coords: Point2f,
        z: Float,
        emitter: Emitter,
    ) -> Rectangle {
        Rectangle {
            x_coords,
            y_coords,
            z,
            bsdf: Arc::new(Bsdf::Diffuse(Diffuse::new(Vector3f::zeros()))),
            emitter: Some(emitter),
        }
    }

    /// Computes the uv coordinates for a rectangle.
    fn get_uv(&self, pos: Point3f) -> Point2f {
        Point2f::new(
            (pos.x - self.x_coords[0]) / (self.x_coords[1] - self.x_coords[0]),
            (pos.y - self.y_coords[0]) / (self.y_coords[1] - self.y_coords[0]),
        )
    }
}

impl Hittable for Rectangle {
    fn ray_intersect(&self, ray: &Ray, t_min: Float, t_max: Float) -> Option<HitRecord> {
        let t = (self.z - ray.origin().z) / ray.dir().z;

        if t < t_min || t > t_max {
            return None;
        }

        let x = ray.origin().x + t * ray.dir().x;
        let y = ray.origin().y + t * ray.dir().y;
        if x < self.x_coords[0]
            || x > self.x_coords[1]
            || y < self.y_coords[0]
            || y > self.y_coords[1]
        {
            return None;
        }

        let n = Normal3f::new(0.0, 0.0, 1.0);
        let front_face = ray.dir().dot(&n) < 0.0;
        let p = ray.at(t);
        Some(HitRecord::new(
            t,
            p,
            if front_face { n } else { -n },
            self.get_uv(p), // transforming into zero center unit sphere
            &self.bsdf,
            front_face,
            self.emitter(),
        ))
    }

    fn shadow_ray_intersect(&self, ray: &Ray, t_min: Float, t_max: Float) -> bool {
        let t = (self.z - ray.origin().z) / ray.dir().z;

        if t < t_min || t > t_max {
            return false;
        }

        let x = ray.origin().x + t * ray.dir().x;
        let y = ray.origin().y + t * ray.dir().y;
        if x < self.x_coords[0]
            || x > self.x_coords[1]
            || y < self.y_coords[0]
            || y > self.y_coords[1]
        {
            return false;
        }

        return true;
    }

    fn bbox(&self, _time_start: Float, _time_end: Float) -> Option<Bbox> {
        Some(Bbox::new(
            Point3f::new(self.x_coords[0], self.y_coords[0], self.z - 1e-4),
            Point3f::new(self.x_coords[1], self.y_coords[1], self.z + 1e-4),
        ))
    }

    fn is_emitter(&self) -> bool {
        self.emitter.is_some()
    }

    fn emitter(&self) -> &Option<Emitter> {
        &self.emitter
    }
}

/// Printing Rectangle
impl Display for Rectangle {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "Rectangle [ x_ccord = {:?}
            y_coords = {:?} 
            z = {}
            bsdf = {}
            bbox = {} ]",
            self.x_coords.as_slice(),
            self.y_coords.as_slice(),
            self.z,
            self.bsdf,
            self.bbox(0.0, 0.0).unwrap(),
        )
    }
}
