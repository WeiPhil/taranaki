use std::fmt::Debug;

use crate::{
    base::{configparsing::Configurable, ray::Ray, spectrum::Spectrum, vector::*},
    base::{
        configparsing::{variants::spectrum_config_or_illuminant_rgb, TnkiConfigId, UpdateWith},
        records::{DirectLightRecord, Measure, PositionRecord},
        spectrum::{SpectralPdf, SpectrumType},
    },
    emitters::EmitterInterface,
    gen_struct_config,
    scene::Scene,
    textures::{
        constantspectrum::SpectrumDisplayMode, ConstantSpectrum, ConstantSpectrumConfig,
        TextureInterface,
    },
};

#[derive(Clone, Debug)]
pub struct Point {
    /// The intensity of the point light or equivalently its power / 4Pi
    intensity: ConstantSpectrum,
    position: Point3f,
    config_id: TnkiConfigId,
}

gen_struct_config!(PointConfig for Point, {
    position: Point3f = Point3f::new(0.0,0.0,0.0),
    #[serde(deserialize_with="spectrum_config_or_illuminant_rgb")]
    intensity : ConstantSpectrumConfig = ConstantSpectrumConfig::new(Color3f::repeat(1.0), SpectrumType::Illuminant, SpectrumDisplayMode::Raw).into(),
});

impl From<PointConfig> for Point {
    /// Create a new point light
    fn from(config: PointConfig) -> Point {
        let config_id = config.id();
        Point {
            intensity: config.intensity.into(),
            position: config.position,
            config_id,
        }
    }
}
impl UpdateWith<PointConfig> for Point {}

impl EmitterInterface for Point {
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
        rec.pdf = SpectralPdf::from(1.0);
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

    fn pdf_direct(&self, _direct_light_rec: &DirectLightRecord, _scene: &Scene) -> SpectralPdf {
        todo!()
    }

    fn sample_position(&self, _sample: Vector2f, _scene: &Scene) -> PositionRecord {
        PositionRecord::new(self.position, Normal3f::zeros())
            .with_measure(Measure::Dirac)
            .with_pdf(1.0)
    }

    fn pdf_position(&self, pos_sample: &mut PositionRecord, _scene: &Scene) -> SpectralPdf {
        pos_sample.pdf = 1.0;
        pos_sample.measure = Measure::Dirac;
        SpectralPdf::from(1.0)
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
        base::configparsing::ui::{update_on_drag_or_lost_focus, ConfigurableUi},
        scene::SceneEdit,
    };

    impl ConfigurableUi for PointConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut should_update = false;
            egui::CollapsingHeader::new(format!("Point",))
                .id_source(self.id)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("intensity");
                        if self.intensity.configurable_ui(ui, ctx, scene_edits) {
                            should_update = true;
                        }
                    });

                    ui.horizontal(|ui| {
                        ui.label("position");
                        update_on_drag_or_lost_focus(
                            ui.add(
                                egui::DragValue::new(&mut self.position[0])
                                    .speed(0.1)
                                    .prefix("x: "),
                            ),
                            &mut should_update,
                        );

                        update_on_drag_or_lost_focus(
                            ui.add(
                                egui::DragValue::new(&mut self.position[1])
                                    .speed(0.1)
                                    .prefix("y: "),
                            ),
                            &mut should_update,
                        );

                        update_on_drag_or_lost_focus(
                            ui.add(
                                egui::DragValue::new(&mut self.position[2])
                                    .speed(0.1)
                                    .prefix("z: "),
                            ),
                            &mut should_update,
                        );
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
