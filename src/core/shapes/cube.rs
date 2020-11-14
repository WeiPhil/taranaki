use crate::{
    core::{
        bbox::Bbox,
        bsdfs::{Bsdf, Diffuse},
        emitters::Emitter,
        hittable::*,
        ray::Ray,
        shapes::rectangle::Axis,
        shapes::Rectangle,
    },
    utils::{vector::*, Float},
};
use std::{fmt::Display, sync::Arc};

use super::{PrimIdx, Shape, ShapeId, ShapePlugin};

/// A z axis aligned rectangle
#[derive(Debug)]
pub struct Cube {
    /// Unique shape id added at creation
    shape_id: ShapeId,
    min: Point3f,
    max: Point3f,
    bsdf: Arc<Bsdf>,
    emitter: Option<Emitter>,
    sides: [Rectangle; 6],
}

impl Cube {
    fn new_cube_sides(min: Point3f, max: Point3f, bsdf: Arc<Bsdf>) -> [Rectangle; 6] {
        #[rustfmt::skip]
        let sides = [
            Rectangle::new(Axis::XY,Vector2f::new(min.x, max.x),Vector2f::new(min.y, max.y),max.z,bsdf.clone()),
            Rectangle::new(Axis::XY,Vector2f::new(min.x, max.x),Vector2f::new(min.y, max.y),min.z,bsdf.clone()),
            Rectangle::new(Axis::XZ,Vector2f::new(min.x, max.x),Vector2f::new(min.z, max.z),max.y,bsdf.clone()),
            Rectangle::new(Axis::XZ,Vector2f::new(min.x, max.x),Vector2f::new(min.z, max.z),min.y,bsdf.clone()),
            Rectangle::new(Axis::YZ,Vector2f::new(min.y, max.y),Vector2f::new(min.z, max.z),max.x, bsdf.clone()),
            Rectangle::new(Axis::YZ,Vector2f::new(min.y, max.y),Vector2f::new(min.z, max.z),min.x,bsdf.clone()),
        ];
        sides
    }

    pub fn new(min: Point3f, max: Point3f, bsdf: Arc<Bsdf>) -> Cube {
        let sides = Cube::new_cube_sides(min, max, bsdf.clone());

        Cube {
            shape_id: Shape::gen_shape_id(),
            min,
            max,
            bsdf,
            emitter: None,
            sides,
        }
    }

    pub fn new_as_emitter(min: Point3f, max: Point3f, emitter: Emitter) -> Cube {
        let bsdf = Arc::new(Bsdf::Diffuse(Diffuse::new(Vector3f::zeros())));
        let sides = Cube::new_cube_sides(min, max, bsdf.clone());
        Cube {
            shape_id: Shape::gen_shape_id(),
            min,
            max,
            bsdf: bsdf,
            emitter: Some(emitter),
            sides,
        }
    }
}

impl ShapePlugin for Cube {
    fn get_num_primitives(&self) -> usize {
        1
    }

    fn get_shape_id(&self) -> ShapeId {
        self.shape_id
    }
}

impl Hittable for Cube {
    fn ray_intersect(
        &self,
        idx: PrimIdx,
        ray: &Ray,
        t_min: Float,
        t_max: Float,
    ) -> Option<HitRecord> {
        // brute force intersection
        let mut intersection = None;
        let mut closest_so_far = t_max;
        for object in self.sides.iter() {
            if let Some(temp_rec) = object.ray_intersect(idx, &ray, t_min, closest_so_far) {
                closest_so_far = temp_rec.t;
                intersection = Some(temp_rec);
            }
        }
        intersection
    }

    fn shadow_ray_intersect(&self, idx: PrimIdx, ray: &Ray, t_min: Float, t_max: Float) -> bool {
        for object in self.sides.iter() {
            if object.shadow_ray_intersect(idx, &ray, t_min, t_max) {
                return true;
            }
        }
        false
    }

    fn bbox(&self, _idx: PrimIdx, _time_start: Float, _time_end: Float) -> Option<Bbox> {
        Some(Bbox::new(self.min, self.max))
    }

    fn is_emitter(&self) -> bool {
        self.emitter.is_some()
    }

    fn emitter(&self) -> &Option<Emitter> {
        &self.emitter
    }
}

/// Printing Cube
impl Display for Cube {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "Cube [ min = {:?}
            max = {:?} 
            bsdf = {}]",
            // bbox = {}
            self.min.as_slice(),
            self.max.as_slice(),
            self.bsdf,
            // self.bbox(0, 0.0, 0.0).unwrap(),
        )
    }
}
