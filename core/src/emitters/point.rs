use std::fmt::Debug;

use crate::{
    base::Float,
    base::{
        configparsing::TnkiConfigId,
        records::{DirectLightRecord, Measure, PositionRecord},
    },
    base::{
        configparsing::{variants::illuminant_rgb_or_rgb_spectrum_config, Configurable},
        ray::Ray,
        spectrum::{rgb::RgbSpectrum, Spectrum},
        vector::*,
    },
    emitters::EmitterPlugin,
    gen_struct_config,
    scene::Scene,
    textures::{ConstantTexture, TexturePlugin},
};

#[derive(Clone, Debug)]
pub struct Point {
    /// The intensity of the point light or equivalently its power / 4Pi
    intensity: ConstantTexture,
    position: Point3f,
    config_id: TnkiConfigId,
}

gen_struct_config!(PointConfig for Point, {
    position: Point3f where "default_position" = Point3f::new(0.0,0.0,0.0),
    #[serde(deserialize_with="illuminant_rgb_or_rgb_spectrum_config")]
    intensity : RgbSpectrum where "default_intensity" = RgbSpectrum::Illuminant { rgb: Color3f::repeat(1.0) },
});

impl Point {
    /// Create a new point light
    pub fn new(config: PointConfig) -> Point {
        let config_id = config.id();
        Point {
            intensity: ConstantTexture::from_rgb_spectrum(config.intensity),
            position: config.position,
            config_id,
        }
    }
}

impl EmitterPlugin for Point {
    #[allow(unused_variables)]
    fn emitted_radiance(&self, ray: &Ray) -> Spectrum {
        #[cfg(feature = "rgb")]
        {
            self.intensity.eval_at(&Point2f::origin())
        }
        #[cfg(feature = "spectral")]
        {
            self.intensity.eval_at(&Point2f::origin(), &ray.wavelengths)
        }
    }

    #[allow(unused_variables)]
    fn eval(&self, _emit_pos_rec: &PositionRecord, ray: &Ray) -> Spectrum {
        #[cfg(feature = "rgb")]
        {
            self.intensity.eval_at(&Point2f::origin())
        }
        #[cfg(feature = "spectral")]
        {
            self.intensity.eval_at(&Point2f::origin(), &ray.wavelengths)
        }
    }

    fn sample_direct(
        &self,
        rec: &mut DirectLightRecord,
        _sample: Vector2f,
        _scene: &Scene,
    ) -> Spectrum {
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

        #[cfg(feature = "rgb")]
        {
            self.intensity.eval_at(&Point2f::origin()) * inv_dist * inv_dist
        }
        #[cfg(feature = "spectral")]
        {
            self.intensity
                .eval_at(&Point2f::origin(), &rec.ref_its.wavelengths)
                * inv_dist
                * inv_dist
        }
    }

    fn pdf_direct(&self, _direct_light_rec: &DirectLightRecord, _scene: &Scene) -> Float {
        todo!()
    }

    fn sample_position(&self, _sample: Vector2f, _scene: &Scene) -> PositionRecord {
        PositionRecord::new(self.position, Normal3f::zeros())
            .with_measure(Measure::Dirac)
            .with_pdf(1.0)
    }

    fn pdf_position(&self, pos_sample: &mut PositionRecord, _scene: &Scene) -> Float {
        pos_sample.pdf = 1.0;
        pos_sample.measure = Measure::Dirac;
        1.0
    }

    fn config_id(&self) -> TnkiConfigId {
        self.config_id
    }
}
