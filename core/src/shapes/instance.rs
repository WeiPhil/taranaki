use crate::{
    gen_struct_config,
    utils::{vector::*, Float},
    {bbox::Bbox3f, emitters::Emitter, ray::Ray, shapes::Shape},
};
use std::{
    fmt::Display,
    sync::{Arc, Weak},
};

use super::{ItsRecord, PrimIdx, ShapeId, ShapePlugin, ShapeRef};

/// An instance of a shape
#[derive(Debug)]
pub struct Instance {
    /// Unique shape id added at creation (independent of the instance)
    shape_id: ShapeId,
    shape: Arc<Shape>,
    offset: Vector3f,
}

gen_struct_config!(InstanceConfig for Instance, {
    #[serde(skip)]
    shape: Weak<Shape> = Weak::new() ,
    offset: Vector3f = Vector3f::new(1.0,1.0,1.0),
});

impl Instance {
    pub fn new(config: InstanceConfig) -> Instance {
        if let Some(shape) = config.shape.upgrade() {
            Instance {
                shape_id: Shape::gen_shape_id(),
                shape,
                offset: config.offset,
            }
        } else {
            panic!("Incomplete InstanceConfig : Impossible to create an instance without a reference to a shape.")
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
    fn ray_intersect_shape(&self, ray: &Ray) -> Option<ItsRecord> {
        let mut moved_ray = ray.clone();
        moved_ray.origin -= self.offset;
        let mut hit = self.shape.ray_intersect_shape(&moved_ray);

        if let Some(rec) = &mut hit {
            // change reference to current instance
            rec.shape = ShapeRef::Instance(self);
            rec.pos += self.offset;
        }
        hit
    }

    fn ray_intersect(&self, idx: PrimIdx, ray: &Ray) -> Option<ItsRecord> {
        let mut moved_ray = ray.clone();
        moved_ray.origin -= self.offset;
        let mut hit = self.shape.ray_intersect(idx, &moved_ray);

        if let Some(rec) = &mut hit {
            rec.pos += self.offset;
        }
        hit
    }

    fn shadow_ray_intersect(&self, idx: PrimIdx, ray: &Ray) -> bool {
        let mut moved_ray = ray.clone();
        moved_ray.origin -= self.offset;
        self.shape.shadow_ray_intersect(idx, &moved_ray)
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

    fn emitter(&self) -> Option<&Arc<Emitter>> {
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
