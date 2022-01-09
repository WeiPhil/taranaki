use crate::{
    base::{
        bbox::Bbox3f,
        configparsing::{variants::spectrum_config_or_illuminant_rgb, Configurable, TnkiConfigId},
        ray::Ray,
        records::{DirectLightRecord, Measure, PositionRecord},
        spectrum::{SpectralPdf, Spectrum, SpectrumType, Zero},
        vector::*,
        warp, Float,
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
#[derive(Clone)]
pub struct Constant {
    intensity: ConstantSpectrum,
    scene_center: Option<Point3f>,
    scene_radius: Option<Float>,
    config_id: TnkiConfigId,
}

gen_struct_config!(ConstantConfig for Constant, {
    #[serde(deserialize_with="spectrum_config_or_illuminant_rgb")]
    intensity : ConstantSpectrumConfig = ConstantSpectrumConfig::new(Color3f::repeat(1.0), SpectrumType::Illuminant, SpectrumDisplayMode::Raw).into()
});

impl From<ConstantConfig> for Constant {
    /// Create a new constant emitter with the given color
    fn from(config: ConstantConfig) -> Constant {
        let config_id = config.id();
        Constant {
            intensity: config.intensity.into(),
            scene_center: None,
            scene_radius: None,
            config_id,
        }
    }
}

impl Constant {
    /// Configures a constant emitter for the given scene bbox and center
    pub fn configure(&mut self, scene_bbox: &Bbox3f, scene_center: Point3f) {
        self.scene_center = Some(scene_center);
        self.scene_radius = Some((scene_bbox.max - scene_center).norm());
    }
}

impl EmitterInterface for Constant {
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
        sample: Vector2f,
        _scene: &Scene,
    ) -> Spectrum {
        rec.dir = Some(warp::square_to_uniform_sphere(sample));
        rec.dist = self.scene_radius;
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

    fn sample_position(&self, sample: Vector2f, _scene: &Scene) -> PositionRecord {
        let dir = warp::square_to_uniform_sphere(sample);

        PositionRecord {
            pos: self.scene_center.unwrap() + dir * self.scene_radius.unwrap(),
            n: -dir,
            pdf: warp::square_to_uniform_sphere_pdf(),
            measure: Measure::SolidAngle,
        }
    }

    fn pdf_position(&self, pos_sample: &mut PositionRecord, _scene: &Scene) -> SpectralPdf {
        pos_sample.pdf = warp::square_to_uniform_sphere_pdf();
        pos_sample.measure = Measure::SolidAngle;
        SpectralPdf::from(pos_sample.pdf)
    }

    fn is_environment(&self) -> bool {
        true
    }

    fn config_id(&self) -> TnkiConfigId {
        self.config_id
    }
}

impl Debug for Constant {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "ConstantEmitter [ radiance = {:?} ]", self.intensity)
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

    impl UpdateWith<ConstantConfig> for Constant {}

    impl ConfigurableUi for ConstantConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut should_update = false;
            egui::CollapsingHeader::new(format!("Constant",))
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
