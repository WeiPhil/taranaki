use std::fmt::Display;

use super::{EmitterDirectRecord, EmitterPlugin};
use crate::{
    textures::{ConstantTexture, Texture},
    utils::vector::*,
    utils::Float,
};

#[derive(Debug, Clone)]
pub struct Point {
    intensity: Color3f,
    position: Point3f,
}

impl Point {
    /// Create a new point light
    pub fn new(intensity: Color3f, position: Point3f) -> Point {
        Point {
            intensity,
            position,
        }
    }
}

impl EmitterPlugin for Point {
    fn sample_direct(
        &self,
        emit_direct_rec: &mut EmitterDirectRecord,
        sample: Vector2f,
    ) -> (Color3f, Float) {
        let dir = emit_direct_rec.ref_its.pos - self.position;
        let dir_norm = dir.norm();
        let inv_dist = 1.0 / dir_norm;
        emit_direct_rec.dist = Some(dir_norm);
        emit_direct_rec.dir = Some(dir.normalize());
        emit_direct_rec.emit_n = Some(Normal3f::zeros());
        emit_direct_rec.emit_pos = Some(self.position);
        emit_direct_rec.emitter = None;
        (self.intensity * inv_dist * inv_dist, 1.0)
    }

    fn eval_direct(&self, emit_direct_rec: &EmitterDirectRecord) -> Color3f {
        todo!()
    }

    fn pdf_direct(&self, emit_direct_rec: &EmitterDirectRecord) -> Float {
        todo!()
    }
}

impl Display for Point {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "PointEmitter [ radiance = {}
        position = {} ]",
            self.intensity, self.position
        )
    }
}
