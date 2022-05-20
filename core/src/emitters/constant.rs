use crate::{
    base::{
        bbox::Bbox3f,
        configparsing::{variants::spectrum_config_or_illuminant_rgb, Configurable, TnkiConfigId},
        ray::Ray,
        records::{DirectLightRecord, Measure, PositionRecord},
        spectrum::{SpectralPdf, Spectrum, SpectrumType, Zero},
        vector::*,
        warp, Float, ScalarFloat,
    },
    emitters::EmitterInterface,
    gen_struct_config,
    scene::Scene,
    textures::{
        constantspectrum::SpectrumDisplayMode, ConstantSpectrum, ConstantSpectrumConfig,
        TextureInterface,
    },
};
use std::fmt::Debug;

/// A constant emitter
#[derive(Clone, Debug)]
pub struct ConstantEmitter {
    intensity: ConstantSpectrum,
    scene_center: Option<Point3f>,
    scene_radius: Option<Float>,
    config_id: TnkiConfigId,
}

gen_struct_config!(ConstantEmitterConfig for ConstantEmitter, {
    #[serde(deserialize_with="spectrum_config_or_illuminant_rgb")]
    intensity : ConstantSpectrumConfig = ConstantSpectrumConfig::new(Color3f::repeat(1.0), SpectrumType::Illuminant, SpectrumDisplayMode::Raw)
});

impl From<ConstantEmitterConfig> for ConstantEmitter {
    /// Create a new constant emitter with the given color
    fn from(config: ConstantEmitterConfig) -> ConstantEmitter {
        let config_id = config.id();
        ConstantEmitter {
            intensity: config.intensity.into(),
            scene_center: None,
            scene_radius: None,
            config_id,
        }
    }
}

impl ConstantEmitter {
    /// Configures a constant emitter for the given scene bbox and center
    pub fn configure(&mut self, scene_bbox: &Bbox3f, scene_center: Point3f) {
        self.scene_center = Some(scene_center);
        self.scene_radius = Some((scene_bbox.max - scene_center).norm());
    }
}

impl EmitterInterface for ConstantEmitter {
    #[allow(unused_variables)]
    fn eval_env(&self, ray: &Ray) -> Spectrum {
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
        sample: Vector2f,
        _scene: &Scene,
    ) -> Spectrum {
        rec.dir = Some(warp::square_to_uniform_sphere(sample));
        rec.dist = Some(Float::from(ScalarFloat::MAX));
        rec.measure = Measure::SolidAngle;
        rec.pdf = SpectralPdf::from(warp::square_to_uniform_sphere_pdf());

        if rec.pdf.is_zero() {
            Spectrum::zero()
        } else {
            #[cfg(feature = "rgb")]
            {
                self.intensity.eval_at(&Point2f::origin()) / rec.pdf
            }
            #[cfg(feature = "spectral")]
            {
                self.intensity
                    .eval_at(&Point2f::origin(), &rec.ref_its.wavelengths)
                    / rec.pdf
            }
        }
    }

    fn pdf_direct(&self, _direct_light_rec: &DirectLightRecord, _scene: &Scene) -> SpectralPdf {
        SpectralPdf::from(warp::square_to_uniform_sphere_pdf())
    }

    #[allow(unused_variables)]
    fn eval_position(&self, _emit_pos_rec: &PositionRecord, ray: &Ray) -> Spectrum {
        #[cfg(feature = "rgb")]
        {
            self.intensity.eval_at(&Point2f::origin())
        }
        #[cfg(feature = "spectral")]
        {
            self.intensity.eval_at(&Point2f::origin(), &ray.wavelengths)
        }
    }

    #[allow(unreachable_code)]
    fn sample_position(&self, _sample: Vector2f, _scene: &Scene) -> PositionRecord {
        // Not used yet for distant lights
        unreachable!();

        let dir = warp::square_to_uniform_sphere(_sample);

        PositionRecord {
            pos: self.scene_center.unwrap() + dir * self.scene_radius.unwrap(),
            n: -dir,
            pdf: warp::square_to_uniform_sphere_pdf(),
            measure: Measure::SolidAngle,
        }
    }

    #[allow(unreachable_code)]
    fn pdf_position(&self, _pos_sample: &mut PositionRecord, _scene: &Scene) -> SpectralPdf {
        // Not used yet for distant lights
        unreachable!();

        _pos_sample.pdf = warp::square_to_uniform_sphere_pdf();
        _pos_sample.measure = Measure::SolidAngle;
        SpectralPdf::from(_pos_sample.pdf)
    }

    fn is_environment(&self) -> bool {
        true
    }

    fn config_id(&self) -> TnkiConfigId {
        self.config_id
    }
}

#[cfg(feature = "gui")]
mod gui {

    use std::collections::HashMap;

    use super::*;
    use crate::{
        base::configparsing::ui::{ConfigurableUi, UpdateWith},
        scene::SceneEdit,
    };

    impl UpdateWith<ConstantEmitterConfig> for ConstantEmitter {}

    impl ConfigurableUi for ConstantEmitterConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::Context,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut should_update = false;
            egui::CollapsingHeader::new("Constant")
                .id_source(self.id)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("intensity");
                        if self.intensity.configurable_ui(ui, ctx, scene_edits) {
                            should_update = true;
                        }
                    });
                });

            if should_update {
                let new_config = self.clone();
                let new_config_id = new_config.id();
                scene_edits.insert(
                    new_config_id,
                    Box::new(move |scene: &mut Scene| {
                        scene.update_emitter(new_config_id, new_config.into())
                    }),
                );
            }
            false
        }
    }
}
