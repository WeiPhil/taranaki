use std::fmt::Display;

use crate::{
    emitters::EmitterPlugin,
    gen_struct_config,
    records::{EmitterDirectRecord, SamplingMeasure, ShapePositionSample},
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
    fn sample_direct(&self, rec: &mut EmitterDirectRecord, _sample: Vector2f) -> (Color3f, Float) {
        if let Some(ref_its) = rec.ref_its {
            let dir = ref_its.pos - self.position;
            let dir_norm = dir.norm();
            let inv_dist = 1.0 / dir_norm;
            rec.dist = Some(dir_norm);
            rec.dir = Some(dir.normalize());
            rec.emitter_sample = Some(ShapePositionSample {
                pos: self.position,
                n: Normal3f::zeros(),
                pdf: 1.0,
                measure: SamplingMeasure::Discrete,
            });
            rec.emitter = None;
            (self.intensity * INV_4PI * inv_dist * inv_dist, 1.0)
        } else {
            panic!("ref_its is None");
        }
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
