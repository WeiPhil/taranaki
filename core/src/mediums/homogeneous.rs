use crate::{
    bbox::Bbox3f,
    bsdfs::Bsdf,
    emitters::Emitter,
    ray::Ray,
    shapes::ItsRecord,
    shapes::PrimIdx,
    shapes::Shape,
    shapes::ShapeRef,
    shapes::{ShapeId, ShapePlugin},
    utils::frame::Frame,
    utils::{vector::*, Float, INF, NEG_INF},
};
use rand::thread_rng;
use std::{fmt::Display, sync::Arc};

use super::MediumRef;

/// A homogenous participating medium
#[derive(Debug)]
pub struct Homogeneous {
    shape_id: ShapeId,
    boundary: Arc<Shape>,
    phase: Arc<Bsdf>,
    neg_inv_density: Float,
}

impl Homogeneous {
    pub fn new(boundary: Arc<Shape>, phase: Arc<Bsdf>, density: Float) -> Homogeneous {
        Homogeneous {
            shape_id: Shape::gen_shape_id(),
            boundary,
            phase,
            neg_inv_density: -1.0 / density,
        }
    }

    pub fn new_as_emitter(boundary: Arc<Shape>, phase: Arc<Bsdf>, density: Float) -> Homogeneous {
        Homogeneous {
            shape_id: Shape::gen_shape_id(),
            boundary,
            phase,
            neg_inv_density: -1.0 / density,
        }
    }
}

impl ShapePlugin for Homogeneous {
    fn get_num_primitives(&self) -> usize {
        self.boundary.get_num_primitives()
    }

    fn get_shape_id(&self) -> ShapeId {
        self.shape_id
    }

    /// TEMPORARY BRUTEFORCE METHOD FOR SHAPE INTERSECTION IN VOLUMES OR DEBUGGING
    fn ray_intersect_shape(&self, ray: &Ray, t_min: Float, t_max: Float) -> Option<ItsRecord> {
        self.boundary.ray_intersect_shape(ray, t_min, t_max)
    }

    fn ray_intersect(
        &self,
        idx: PrimIdx,
        ray: &Ray,
        t_min: Float,
        t_max: Float,
    ) -> Option<ItsRecord> {
        if let Some(rec1) = &mut self.boundary.ray_intersect(idx, ray, NEG_INF, INF) {
            if let Some(rec2) = &mut self.boundary.ray_intersect_shape(ray, rec1.t + 1e-4, INF) {
                if rec1.t < t_min {
                    rec1.t = t_min
                };
                if rec2.t > t_max {
                    rec2.t = t_max
                };

                if rec1.t >= rec2.t {
                    return None;
                }

                if rec1.t < 0.0 {
                    rec1.t = 0.0;
                }
                let mut rng = thread_rng();
                use crate::rand::Rng;

                let ray_length = ray.dir().norm();
                let distance_inside_boundary = (rec2.t - rec1.t) * ray_length;
                let hit_distance = self.neg_inv_density * rng.gen::<Float>().ln();

                if hit_distance > distance_inside_boundary {
                    return None;
                }

                // Filling dummy values except phase function
                let t = rec1.t + hit_distance / ray_length;
                return Some(ItsRecord::new(
                    rec1.sh_frame.to_local(&-ray.dir()), // TODO: should check that boundary indeed uses sh_frame too (fun bug incoming if not)
                    t,
                    ray.at(t),
                    Frame::new(Vector3f::zeros(), Vector3f::zeros(), Vector3f::zeros()),
                    Frame::new(Vector3f::zeros(), Vector3f::zeros(), Vector3f::zeros()),
                    Point2f::origin(),
                    &self.phase,
                    ShapeRef::Medium(MediumRef::Homogeneous(self)),
                ));
            }
        }
        None
    }

    fn shadow_ray_intersect(&self, idx: PrimIdx, ray: &Ray, t_min: Float, t_max: Float) -> bool {
        if let Some(rec1) = &mut self.boundary.ray_intersect(idx, ray, NEG_INF, INF) {
            if let Some(rec2) = &mut self.boundary.ray_intersect(idx, ray, rec1.t + 1e-4, INF) {
                if rec1.t < t_min {
                    rec1.t = t_min
                };
                if rec2.t > t_max {
                    rec2.t = t_max
                };

                if rec1.t >= rec2.t {
                    return false;
                }

                if rec1.t < 0.0 {
                    rec1.t = 0.0;
                }
                let mut rng = thread_rng();
                use crate::rand::Rng;

                let ray_length = ray.dir().norm();
                let distance_inside_boundary = (rec2.t - rec1.t) * ray_length;
                let hit_distance = self.neg_inv_density * rng.gen::<Float>().ln();

                if hit_distance > distance_inside_boundary {
                    return false;
                }
                return true;
            }
        }
        false
    }

    fn bbox(&self, idx: PrimIdx, time_start: Float, time_end: Float) -> Option<Bbox3f> {
        self.boundary.bbox(idx, time_start, time_end)
    }

    fn is_emitter(&self) -> bool {
        self.boundary.is_emitter()
    }

    fn emitter(&self) -> Option<&Emitter> {
        self.boundary.emitter()
    }
}

/// Printing  Homogeneous
impl Display for Homogeneous {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "Homogeneous [ {}
            bbox = {} ]",
            self.boundary,
            self.bbox(0, 0.0, 0.0).unwrap(),
        )
    }
}
