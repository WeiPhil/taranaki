use std::fmt::Debug;

use crate::{
    base::records::{DirectLightRecord, Measure, PositionRecord},
    base::Float,
    base::{
        ray::Ray,
        spectrum::{Spectrum, SpectrumConversions},
        vector::*,
        INV_4PI, PI,
    },
    emitters::EmitterPlugin,
    gen_struct_config,
    scene::ConfigureWithScene,
};

#[derive(Clone, Debug)]
pub struct Point {
    /// The intensity of the point light or equivalently its power / 4Pi
    power: Spectrum,
    intensity: Spectrum,
    position: Point3f,
}

gen_struct_config!(PointConfig for Point, {
    power: Option<Color3f> where "default_power" = None,
    intensity: Option<Color3f> where "default_intensity" = None,
    position: Point3f where "default_position" = Point3f::new(0.0,0.0,0.0)
});

impl Point {
    /// Create a new point light
    pub fn new(config: PointConfig) -> Point {
        let power;
        let intensity;
        if let Some(inner_power) = config.power {
            if config.intensity.is_some() {
                panic!("Only intensity OR power can be specified for a point light source");
            } else {
                power = Spectrum::from_rgb(&inner_power);
                intensity = power * INV_4PI;
            }
        } else if let Some(inner_intensity) = config.intensity {
            if config.power.is_some() {
                panic!("Only intensity OR power can be specified for a point light source");
            } else {
                intensity = Spectrum::from_rgb(&inner_intensity);
                power = intensity * 4.0 * PI;
            }
        } else {
            panic!("An intensity OR power must be specified for a point light source");
        }

        Point {
            intensity,
            power,
            position: config.position,
        }
    }
}

impl ConfigureWithScene for Point {}

impl EmitterPlugin for Point {
    fn emitted_radiance(&self, _ray: &Ray) -> Spectrum {
        self.intensity
    }

    fn eval(&self, _emit_pos_rec: &PositionRecord, _ray: &Ray) -> Spectrum {
        self.intensity
    }

    fn sample_direct(&self, rec: &mut DirectLightRecord, _sample: Vector2f) -> Spectrum {
        let dir = self.position - rec.ref_its.pos;
        let dir_norm = dir.norm();
        let inv_dist = 1.0 / dir_norm;
        rec.dist = Some(dir_norm);
        rec.dir = Some(dir.normalize());
        rec.emit_pos_rec = Some(
            PositionRecord::new(self.position, Normal3f::zeros())
                .with_measure(Measure::Dirac)
                .with_pdf(1.0),
        );
        rec.pdf = 1.0;
        rec.measure = Measure::Dirac;
        self.intensity * inv_dist * inv_dist
    }

    fn pdf_direct(&self, _direct_light_rec: &DirectLightRecord) -> Float {
        todo!()
    }

    fn sample_position(&self, _sample: Vector2f) -> PositionRecord {
        PositionRecord::new(self.position, Normal3f::zeros())
            .with_measure(Measure::Dirac)
            .with_pdf(1.0)
    }

    fn pdf_position(&self, pos_sample: &mut PositionRecord) -> Float {
        pos_sample.pdf = 1.0;
        pos_sample.measure = Measure::Dirac;
        1.0
    }
}
