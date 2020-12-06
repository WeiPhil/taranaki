use crate::{
    utils::{vector::*, Float},
    {bbox::Bbox3f, emitters::Emitter, ray::Ray, shapes::Shape},
};
use std::{fmt::Display, sync::Arc};

use super::{ItsRecord, PrimIdx, ShapeId, ShapePlugin, ShapeRef};

/// An instance of a shape
#[derive(Debug)]
pub struct Instance {
    /// Unique shape id added at creation (independent of the instance)
    shape_id: ShapeId,
    shape: Arc<Shape>,
    offset: Vector3f,
}

impl Instance {
    pub fn new(shape: Arc<Shape>, offset: Vector3f) -> Instance {
        Instance {
            shape_id: Shape::gen_shape_id(),
            shape,
            offset,
        }
    }

    pub fn new_as_emitter(shape: Arc<Shape>, offset: Vector3f) -> Instance {
        Instance {
            shape_id: Shape::gen_shape_id(),
            shape,
            offset,
        }
    }
}

impl ShapePlugin for Instance {
    fn get_num_primitives(&self) -> usize {
        self.shape.get_num_primitives()
    }

    fn get_shape_id(&self) -> ShapeId {
        self.shape_id
    }

    /// TEMPORARY BRUTEFORCE METHOD FOR SHAPE INTERSECTION IN VOLUMES OR DEBUGGING
    fn ray_intersect_shape(&self, ray: &Ray, t_min: Float, t_max: Float) -> Option<ItsRecord> {
        let moved_ray = Ray::new(ray.origin() - self.offset, *ray.dir(), ray.time());
        let mut hit = self.shape.ray_intersect_shape(&moved_ray, t_min, t_max);

        if let Some(rec) = &mut hit {
            // change reference to current instance
            rec.shape = ShapeRef::Instance(self);
            rec.pos += self.offset;
        }
        hit
    }

    fn ray_intersect(
        &self,
        idx: PrimIdx,
        ray: &Ray,
        t_min: Float,
        t_max: Float,
    ) -> Option<ItsRecord> {
        let moved_ray = Ray::new(ray.origin() - self.offset, *ray.dir(), ray.time());
        let mut hit = self.shape.ray_intersect(idx, &moved_ray, t_min, t_max);

        if let Some(rec) = &mut hit {
            rec.pos += self.offset;
        }
        hit
    }

    fn shadow_ray_intersect(&self, idx: PrimIdx, ray: &Ray, t_min: Float, t_max: Float) -> bool {
        let moved_ray = Ray::new(ray.origin() - self.offset, *ray.dir(), ray.time());
        self.shape
            .shadow_ray_intersect(idx, &moved_ray, t_min, t_max)
    }

    fn bbox(&self, idx: PrimIdx, time_start: Float, time_end: Float) -> Option<Bbox3f> {
        if let Some(bbox) = &mut self.shape.bbox(idx, time_start, time_end) {
            return Some(Bbox3f::new(bbox.min + self.offset, bbox.max + self.offset));
        }
        None
    }

    fn is_emitter(&self) -> bool {
        self.shape.is_emitter()
    }

    fn emitter(&self) -> Option<&Emitter> {
        self.shape.emitter()
    }
}

/// Printing Instance
impl Display for Instance {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "Instanceof [ {} ]",
            // bbox = {}
            self.shape,
            // self.bbox(0.0, 0.0).unwrap(),
        )
    }
}
