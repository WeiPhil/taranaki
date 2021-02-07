use crate::base::warp;
use crate::{
    base::records::DirectLightRecord,
    base::Float,
    base::{records::SamplingMeasure, vector::*},
    emitters::EmitterPlugin,
    gen_struct_config,
};
use crate::{
    base::records::PositionRecord,
    scene::{ConfigureWithScene, Scene},
};
use std::fmt::Debug;

/// A constant emitter
#[derive(Clone)]
pub struct Constant {
    intensity: Color3f,
    scene_center: Option<Point3f>,
    scene_radius: Option<Float>,
}

gen_struct_config!(ConstantConfig for Constant, {
    intensity: Color3f where "default_intensity" = Color3f::new(1.0,1.0,1.0)
});

impl Constant {
    /// Create a new constant emitter with the given color
    pub fn new(config: ConstantConfig) -> Constant {
        Constant {
            intensity: config.intensity.into(),
            scene_center: None,
            scene_radius: None,
        }
    }
}

impl ConfigureWithScene for Constant {
    fn configure_with_scene(&mut self, scene: &mut Scene) {
        let bbox = scene.bbox().unwrap();
        let center = Point3f::from((bbox.min.coords + bbox.max.coords) * 0.5);
        self.scene_center = Some(center);
        self.scene_radius = Some((bbox.max - center).norm());
    }
}

impl EmitterPlugin for Constant {
    fn emitted_radiance(&self, _dir: &Vector3f) -> Color3f {
        self.intensity
    }

    fn eval(&self, _emit_pos_rec: &PositionRecord, _dir: &Vector3f) -> Color3f {
        self.intensity
    }

    fn sample_direct(&self, rec: &mut DirectLightRecord, sample: Vector2f) -> Color3f {
        rec.dir = Some(warp::square_to_uniform_sphere(sample));
        rec.dist = self.scene_radius;
        rec.measure = SamplingMeasure::SolidAngle;
        rec.pdf = warp::square_to_uniform_sphere_pdf();

        if rec.pdf == 0.0 {
            return Color3f::zeros();
        } else {
            self.intensity / rec.pdf
        }
    }

    fn pdf_direct(&self, _direct_light_rec: &DirectLightRecord) -> Float {
        warp::square_to_uniform_sphere_pdf()
    }

    fn sample_position(&self, sample: Vector2f) -> PositionRecord {
        let dir = warp::square_to_uniform_sphere(sample);

        PositionRecord {
            pos: self.scene_center.unwrap() + dir * self.scene_radius.unwrap(),
            n: -dir,
            pdf: warp::square_to_uniform_sphere_pdf(),
            measure: SamplingMeasure::SolidAngle,
        }
    }

    fn pdf_position(&self, pos_sample: &mut PositionRecord) -> Float {
        pos_sample.pdf = warp::square_to_uniform_sphere_pdf();
        pos_sample.measure = SamplingMeasure::SolidAngle;
        pos_sample.pdf
    }
    fn is_environment(&self) -> bool {
        true
    }
}

impl Debug for Constant {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "ConstantEmitter [ radiance = {:?} ]", self.intensity)
    }
}
