use crate::{
    core::{bbox::Bbox, emitters::Emitter, hittable::*, primitives::Primitive, ray::Ray},
    utils::{vector::*, Float},
};
use std::{fmt::Display, sync::Arc};

/// An instance of a primitive
pub struct Instance {
    primitive: Arc<Primitive>,
    offset: Vector3f,
}

impl Instance {
    pub fn new(primitive: Arc<Primitive>, offset: Point3f) -> Instance {
        Instance { primitive, offset }
    }

    pub fn new_as_emitter(primitive: Arc<Primitive>, offset: Point3f) -> Instance {
        Instance { primitive, offset }
    }
}

impl Hittable for Instance {
    fn ray_intersect(&self, ray: &Ray, t_min: Float, t_max: Float) -> Option<HitRecord> {
        let moved_ray = Ray::new(ray.origin() - self.offset, ray.dir().clone(), ray.time());
        let mut hit = self.primitive.ray_intersect(&moved_ray, t_min, t_max);

        if let Some(rec) = &mut hit {
            rec.p += self.offset;
        }
        hit
    }

    fn shadow_ray_intersect(&self, ray: &Ray, t_min: Float, t_max: Float) -> bool {
        let moved_ray = Ray::new(ray.origin() - self.offset, ray.dir().clone(), ray.time());
        self.primitive
            .shadow_ray_intersect(&moved_ray, t_min, t_max)
    }

    fn bbox(&self, time_start: Float, time_end: Float) -> Option<Bbox> {
        if let Some(bbox) = &mut self.primitive.bbox(time_start, time_end) {
            return Some(Bbox::new(
                bbox.min() + self.offset,
                bbox.max() + self.offset,
            ));
        }
        None
    }

    fn is_emitter(&self) -> bool {
        self.primitive.is_emitter()
    }

    fn emitter(&self) -> &Option<Emitter> {
        &self.primitive.emitter()
    }
}

/// Printing Instance
impl Display for Instance {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "Instanceof [ {}
            bbox = {} ]",
            self.primitive,
            self.bbox(0.0, 0.0).unwrap(),
        )
    }
}
