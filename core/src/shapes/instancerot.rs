use crate::{
    gen_struct_config,
    utils::{vector::*, Float, INF, NEG_INF},
    {bbox::Bbox3f, emitters::Emitter, ray::Ray, shapes::Shape},
};
use std::{
    fmt::Display,
    sync::{Arc, Weak},
};

use super::{ItsRecord, PrimIdx, ShapeId, ShapePlugin, ShapeRef};

/// An instance of a shape
#[derive(Debug)]
pub struct InstanceRot {
    /// Unique shape id added at creation (independent of the instance)
    shape_id: ShapeId,
    shape: Arc<Shape>,
    sin_theta: Float,
    cos_theta: Float,
}

gen_struct_config!(InstanceRotConfig for InstanceRot, {
    #[serde(skip)]
    shape: Weak<Shape> = Weak::new() ,
    offset: Vector3f = Vector3f::new(1.0,1.0,1.0),
    angle: Float = 0.0,
});

impl InstanceRot {
    pub fn new(config: InstanceRotConfig) -> InstanceRot {
        let (sin_theta, cos_theta) = config.angle.to_radians().sin_cos();

        if let Some(shape) = config.shape.upgrade() {
            InstanceRot {
                shape_id: Shape::gen_shape_id(),
                shape,
                sin_theta,
                cos_theta,
            }
        } else {
            panic!("Incomplete InstanceConfig : Impossible to create an instance without a reference to a shape.")
        }
    }

    pub fn new_as_emitter(shape: Arc<Shape>, angle: Float) -> InstanceRot {
        let (sin_theta, cos_theta) = angle.to_radians().sin_cos();
        InstanceRot {
            shape_id: Shape::gen_shape_id(),
            shape,
            sin_theta,
            cos_theta,
        }
    }
}

impl ShapePlugin for InstanceRot {
    fn get_num_primitives(&self) -> usize {
        self.shape.get_num_primitives()
    }

    fn get_shape_id(&self) -> ShapeId {
        self.shape_id
    }

    /// TEMPORARY BRUTEFORCE METHOD FOR SHAPE INTERSECTION IN VOLUMES OR DEBUGGING
    fn ray_intersect_shape(&self, ray: &Ray) -> Option<ItsRecord> {
        let mut rotated_ray = ray.clone();

        rotated_ray.origin.x = self.cos_theta * ray.origin.x - self.sin_theta * ray.origin.z;
        rotated_ray.origin.z = self.sin_theta * ray.origin.x + self.cos_theta * ray.origin.z;

        rotated_ray.dir.x = self.cos_theta * ray.dir.x - self.sin_theta * ray.dir.z;
        rotated_ray.dir.z = self.sin_theta * ray.dir.x + self.cos_theta * ray.dir.z;

        let mut hit = self.shape.ray_intersect_shape(&rotated_ray);

        if let Some(rec) = &mut hit {
            let mut pos = rec.pos;

            let shading_n = rec.sh_frame.n;
            let mut transformed_n = rec.sh_frame.n;

            pos.x = self.cos_theta * rec.pos.x + self.sin_theta * rec.pos.z;
            pos.z = -self.sin_theta * rec.pos.x + self.cos_theta * rec.pos.z;

            transformed_n.x = self.cos_theta * shading_n.x + self.sin_theta * shading_n.z;
            transformed_n.z = -self.sin_theta * shading_n.x + self.cos_theta * shading_n.z;

            rec.pos = pos;
        }

        hit
    }

    fn ray_intersect(&self, idx: PrimIdx, ray: &Ray) -> Option<ItsRecord> {
        let mut rotated_ray = ray.clone();

        rotated_ray.origin.x = self.cos_theta * ray.origin.x - self.sin_theta * ray.origin.z;
        rotated_ray.origin.z = self.sin_theta * ray.origin.x + self.cos_theta * ray.origin.z;

        rotated_ray.dir.x = self.cos_theta * ray.dir.x - self.sin_theta * ray.dir.z;
        rotated_ray.dir.z = self.sin_theta * ray.dir.x + self.cos_theta * ray.dir.z;

        let mut hit = self.shape.ray_intersect(idx, &rotated_ray);

        if let Some(rec) = &mut hit {
            // change reference to current instance
            rec.shape = ShapeRef::InstanceRot(self);
            let mut pos = rec.pos;

            let shading_n = rec.sh_frame.n;
            let mut transformed_n = rec.sh_frame.n;

            pos.x = self.cos_theta * rec.pos.x + self.sin_theta * rec.pos.z;
            pos.z = -self.sin_theta * rec.pos.x + self.cos_theta * rec.pos.z;

            transformed_n.x = self.cos_theta * shading_n.x + self.sin_theta * shading_n.z;
            transformed_n.z = -self.sin_theta * shading_n.x + self.cos_theta * shading_n.z;

            rec.pos = pos;
        }

        hit
    }

    fn shadow_ray_intersect(&self, idx: PrimIdx, ray: &Ray) -> bool {
        let mut rotated_ray = ray.clone();

        rotated_ray.origin.x = self.cos_theta * ray.origin.x - self.sin_theta * ray.origin.z;
        rotated_ray.origin.z = self.sin_theta * ray.origin.x + self.cos_theta * ray.origin.z;

        rotated_ray.dir.x = self.cos_theta * ray.dir.x - self.sin_theta * ray.dir.z;
        rotated_ray.dir.z = self.sin_theta * ray.dir.x + self.cos_theta * ray.dir.z;

        self.shape.shadow_ray_intersect(idx, &rotated_ray)
    }

    #[allow(clippy::many_single_char_names)]
    fn bbox(&self, idx: PrimIdx, time_start: Float, time_end: Float) -> Option<Bbox3f> {
        if let Some(bbox) = &mut self.shape.bbox(idx, time_start, time_end) {
            let mut min = Point3f::new(INF, INF, INF);
            let mut max = Point3f::new(NEG_INF, NEG_INF, NEG_INF);

            for i in 0..2 {
                for j in 0..2 {
                    for k in 0..2 {
                        let (i, j, k) = (i as Float, j as Float, k as Float);
                        let x = i * bbox.max.x + (1.0 - i) * bbox.min.x;
                        let y = j * bbox.max.y + (1.0 - j) * bbox.min.y;
                        let z = k * bbox.max.z + (1.0 - k) * bbox.min.z;

                        let newx = self.cos_theta * x + self.sin_theta * z;
                        let newz = -self.sin_theta * x + self.cos_theta * z;

                        let tester = Vector3f::new(newx, y, newz);

                        for c in 0..3 {
                            min[c] = min[c].min(tester[c]);
                            max[c] = max[c].max(tester[c]);
                        }
                    }
                }
            }
            return Some(Bbox3f::new(min, max));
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

/// Printing  InstanceRot
impl Display for InstanceRot {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            " InstanceRotof [ {} ]",
            // bbox = {} ,
            self.shape,
            // self.bbox(0.0, 0.0).unwrap(),
        )
    }
}
