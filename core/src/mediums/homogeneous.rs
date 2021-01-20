use crate::{
    bbox::Bbox3f,
    bsdfs::Bsdf,
    emitters::Emitter,
    ray::Ray,
    records::{ItsRecord, ShapePositionSample},
    shapes::{PrimIdx, Shape, ShapeId, ShapePlugin, ShapeRef},
    utils::frame::Frame,
    utils::{vector::*, Float},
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
    fn ray_intersect_shape(&self, ray: &Ray) -> Option<ItsRecord> {
        self.boundary.ray_intersect_shape(ray)
    }

    fn ray_intersect(&self, idx: PrimIdx, ray: &Ray) -> Option<ItsRecord> {
        let t_min = ray.min_t;
        let t_max = ray.max_t;
        let mut ray = ray.clone();
        if let Some(rec1) = &mut self.boundary.ray_intersect(idx, &ray) {
            ray.min_t = rec1.t + 1e-4;
            if let Some(rec2) = &mut self.boundary.ray_intersect_shape(&ray) {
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

                let ray_length = ray.dir.norm();
                let distance_inside_boundary = (rec2.t - rec1.t) * ray_length;
                let hit_distance = self.neg_inv_density * rng.gen::<Float>().ln();

                if hit_distance > distance_inside_boundary {
                    return None;
                }

                // Filling dummy values except phase function
                let t = rec1.t + hit_distance / ray_length;
                return Some(ItsRecord::new(
                    rec1.sh_frame.to_local(&-ray.dir), // TODO: should check that boundary indeed uses sh_frame too (fun bug incoming if not)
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

    fn shadow_ray_intersect(&self, _idx: PrimIdx, _ray: &Ray) -> bool {
        todo!()
    }

    fn bbox(&self, idx: PrimIdx, time_start: Float, time_end: Float) -> Option<Bbox3f> {
        self.boundary.bbox(idx, time_start, time_end)
    }

    fn is_emitter(&self) -> bool {
        false
    }

    fn emitter(&self) -> Option<&Arc<Emitter>> {
        None
    }

    fn set_emitter(&mut self, _emitter: Arc<Emitter>) {
        panic!("`set_emitter` Not implemented for Homogeneous Mediums")
    }

    fn inverse_area(&self) -> Float {
        self.boundary.inverse_area()
    }

    fn area(&self) -> Float {
        self.boundary.area()
    }

    fn sample_position(&self, sample: Vector2f) -> ShapePositionSample {
        self.boundary.sample_position(sample)
    }

    fn pdf_position(&self, pos_sample: &mut ShapePositionSample) -> Float {
        self.boundary.pdf_position(pos_sample)
    }

    fn sample_direct(
        &self,
        _emit_direct_rec: &mut crate::records::EmitterDirectRecord,
        _sample: Vector2f,
    ) -> (Color3f, Float) {
        panic!("`sample_direct` Not implemented for homogeneous mediums")
    }

    fn pdf_direct(&self, _emit_direct_rec: &crate::records::EmitterDirectRecord) -> Float {
        panic!("`sample_direct` Not implemented for homogeneous mediums")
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
