use crate::{
    core::{bbox::Bbox, emitters::Emitter, hittable::*, ray::Ray, shapes::Shape},
    utils::{vector::*, Float, INF, NEG_INF},
};
use std::{fmt::Display, sync::Arc};

use super::{PrimIdx, ShapeId, ShapePlugin};

/// An instance of a shape
#[derive(Debug)]
pub struct InstanceRot {
    /// Unique shape id added at creation (independent of the instance)
    shape_id: ShapeId,
    shape: Arc<Shape>,
    sin_theta: Float,
    cos_theta: Float,
}

impl InstanceRot {
    pub fn new(shape: Arc<Shape>, angle: Float) -> InstanceRot {
        let (sin_theta, cos_theta) = angle.to_radians().sin_cos();
        InstanceRot {
            shape_id: Shape::gen_shape_id(),
            shape,
            sin_theta,
            cos_theta,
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
    fn ray_intersect_shape(&self, ray: &Ray, t_min: Float, t_max: Float) -> Option<HitRecord> {
        let mut origin = ray.origin().clone();
        let mut direction = ray.dir().clone();

        origin[0] = self.cos_theta * ray.origin()[0] - self.sin_theta * ray.origin()[2];
        origin[2] = self.sin_theta * ray.origin()[0] + self.cos_theta * ray.origin()[2];

        direction[0] = self.cos_theta * ray.dir()[0] - self.sin_theta * ray.dir()[2];
        direction[2] = self.sin_theta * ray.dir()[0] + self.cos_theta * ray.dir()[2];

        let rotated_ray = Ray::new(origin, direction, ray.time());

        let mut hit = self.shape.ray_intersect_shape(&rotated_ray, t_min, t_max);

        if let Some(rec) = &mut hit {
            let mut p = rec.p;

            let mut normal = rec.n;

            p[0] = self.cos_theta * rec.p[0] + self.sin_theta * rec.p[2];
            p[2] = -self.sin_theta * rec.p[0] + self.cos_theta * rec.p[2];

            normal[0] = self.cos_theta * rec.n[0] + self.sin_theta * rec.n[2];
            normal[2] = -self.sin_theta * rec.n[0] + self.cos_theta * rec.n[2];

            rec.p = p;
            rec.front_face = rotated_ray.dir().dot(&rec.n) < 0.0;
            rec.n = if rec.front_face { normal } else { -normal }
        }

        hit
    }
}

impl Hittable for InstanceRot {
    fn ray_intersect(
        &self,
        idx: PrimIdx,
        ray: &Ray,
        t_min: Float,
        t_max: Float,
    ) -> Option<HitRecord> {
        let mut origin = ray.origin().clone();
        let mut direction = ray.dir().clone();

        origin[0] = self.cos_theta * ray.origin()[0] - self.sin_theta * ray.origin()[2];
        origin[2] = self.sin_theta * ray.origin()[0] + self.cos_theta * ray.origin()[2];

        direction[0] = self.cos_theta * ray.dir()[0] - self.sin_theta * ray.dir()[2];
        direction[2] = self.sin_theta * ray.dir()[0] + self.cos_theta * ray.dir()[2];

        let rotated_ray = Ray::new(origin, direction, ray.time());

        let mut hit = self.shape.ray_intersect(idx, &rotated_ray, t_min, t_max);

        if let Some(rec) = &mut hit {
            let mut p = rec.p;

            let mut normal = rec.n;

            p[0] = self.cos_theta * rec.p[0] + self.sin_theta * rec.p[2];
            p[2] = -self.sin_theta * rec.p[0] + self.cos_theta * rec.p[2];

            normal[0] = self.cos_theta * rec.n[0] + self.sin_theta * rec.n[2];
            normal[2] = -self.sin_theta * rec.n[0] + self.cos_theta * rec.n[2];

            rec.p = p;
            rec.front_face = rotated_ray.dir().dot(&rec.n) < 0.0;
            rec.n = if rec.front_face { normal } else { -normal }
        }

        hit
    }

    fn shadow_ray_intersect(&self, idx: PrimIdx, ray: &Ray, t_min: Float, t_max: Float) -> bool {
        let mut origin = ray.origin().clone();
        let mut direction = ray.dir().clone();

        origin[0] = self.cos_theta * ray.origin()[0] - self.sin_theta * ray.origin()[2];
        origin[2] = self.sin_theta * ray.origin()[0] + self.cos_theta * ray.origin()[2];

        direction[0] = self.cos_theta * ray.dir()[0] - self.sin_theta * ray.dir()[2];
        direction[2] = self.sin_theta * ray.dir()[0] + self.cos_theta * ray.dir()[2];

        let rotated_ray = Ray::new(origin, direction, ray.time());

        self.shape
            .shadow_ray_intersect(idx, &rotated_ray, t_min, t_max)
    }

    fn bbox(&self, idx: PrimIdx, time_start: Float, time_end: Float) -> Option<Bbox> {
        if let Some(bbox) = &mut self.shape.bbox(idx, time_start, time_end) {
            let mut min = Point3f::new(INF, INF, INF);
            let mut max = Point3f::new(NEG_INF, NEG_INF, NEG_INF);

            for i in 0..2 {
                for j in 0..2 {
                    for k in 0..2 {
                        let (i, j, k) = (i as Float, j as Float, k as Float);
                        let x = i * bbox.max().x + (1.0 - i) * bbox.min().x;
                        let y = j * bbox.max().y + (1.0 - j) * bbox.min().y;
                        let z = k * bbox.max().z + (1.0 - k) * bbox.min().z;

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
            return Some(Bbox::new(min, max));
        }
        None
    }

    fn is_emitter(&self) -> bool {
        self.shape.is_emitter()
    }

    fn emitter(&self) -> &Option<Emitter> {
        &self.shape.emitter()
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
