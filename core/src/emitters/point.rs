use std::fmt::Display;

use crate::{
    emitters::EmitterPlugin,
    gen_struct_config,
    records::{EmitterDirectRecord, PositionRecord, SamplingMeasure},
    utils::Float,
    utils::{vector::*, INV_4PI},
};

#[derive(Debug, Clone)]
pub struct Point {
    /// The intensity of the point light or equivalently its power / 4Pi
    intensity: Color3f,
    position: Point3f,
}

gen_struct_config!(PointConfig for Point, {
    intensity: Color3f where "default_intensity" = Color3f::new(1.0,1.0,1.0),
    position: Point3f where "default_position" = Point3f::new(0.0,0.0,0.0)
});

impl Point {
    /// Create a new point light
    pub fn new(config: PointConfig) -> Point {
        Point {
            intensity: config.intensity.into(),
            position: config.position,
        }
    }
}

impl EmitterPlugin for Point {
    fn sample_direct(
        &self,
        emit_direct_rec: &mut EmitterDirectRecord,
        _sample: Vector2f,
    ) -> Color3f {
        let dir = emit_direct_rec.ref_pos - self.position;
        let dir_norm = dir.norm();
        let inv_dist = 1.0 / dir_norm;
        emit_direct_rec.dist = Some(dir_norm);
        emit_direct_rec.dir = Some(dir.normalize());
        emit_direct_rec.emit_pos_rec = Some(
            PositionRecord::new(self.position, Normal3f::zeros())
                .with_measure(SamplingMeasure::Discrete)
                .with_pdf(1.0),
        );
        emit_direct_rec.pdf = Some(1.0);
        self.intensity * INV_4PI * inv_dist * inv_dist
    }

    fn eval_direct(&self, _emit_direct_rec: &EmitterDirectRecord) -> Color3f {
        todo!()
    }

    fn pdf_direct(&self, _emit_direct_rec: &EmitterDirectRecord) -> Float {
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
