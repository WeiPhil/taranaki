use std::fmt::Debug;

use crate::{
    base::{
        bbox::Bbox3f,
        configparsing::{Configurable, TnkiConfigId},
        ray::Ray,
        records::{DirectLightRecord, Measure, PositionRecord},
        spectrum::{SpectralPdf, Spectrum, SpectrumType, Zero},
        vector::*,
        Float, ScalarFloat,
    },
    emitters::EmitterInterface,
    gen_struct_config,
    scene::Scene,
    textures::{
        constantspectrum::SpectrumDisplayMode, ConstantSpectrum, ConstantSpectrumConfig,
        TextureInterface,
    },
};

/**
 *  A directional emitter represents paralell rays of light originitating at
 *  infinity from a particular direction and with a given incoming radiance.
*/
#[derive(Debug, Clone)]
pub struct DirectionalEmitter {
    radiance: ConstantSpectrum,
    direction: Vector3f,
    scene_center: Option<Point3f>,
    scene_radius: Option<Float>,
    config_id: TnkiConfigId,
}

gen_struct_config!(DirectionalEmitterConfig for DirectionalEmitter, {
    direction : Vector3f = Vector3f::new(0.0,1.0,0.0),
    radiance : ConstantSpectrumConfig = ConstantSpectrumConfig::new(Color3f::repeat(1.0), SpectrumType::Illuminant, SpectrumDisplayMode::Raw),
});

impl From<DirectionalEmitterConfig> for DirectionalEmitter {
    /// Create a new directional emitter with the given incoming radiance and direction
    fn from(config: DirectionalEmitterConfig) -> DirectionalEmitter {
        let config_id = config.id();

        DirectionalEmitter {
            radiance: config.radiance.into(),
            direction: config.direction,
            scene_center: None,
            scene_radius: None,
            config_id,
        }
    }
}

impl DirectionalEmitter {
    /// Configures an environment emitter for the given scene bbox and center
    pub fn configure(&mut self, scene_bbox: &Bbox3f, scene_center: Point3f) {
        self.scene_center = Some(scene_center);
        self.scene_radius = Some((scene_bbox.max - scene_center).norm());
    }
}

impl EmitterInterface for DirectionalEmitter {
    #[allow(unused_variables)]
    fn eval_env(&self, ray: &Ray) -> Spectrum {
        // For a given ray direction a directional emitter always has 0 emitted radiance as it has Dirac measure.
        Spectrum::zero()
    }

    fn sample_direct(
        &self,
        rec: &mut DirectLightRecord,
        _sample: Vector2f,
        _scene: &Scene,
    ) -> Spectrum {
        rec.dir = Some(self.direction.normalize());
        rec.dist = Some(Float::from(ScalarFloat::MAX));

        rec.pdf = SpectralPdf::from(1.0);
        rec.measure = Measure::Dirac;

        #[cfg(feature = "rgb")]
        {
            self.radiance.eval_at(&Point2f::origin())
        }
        #[cfg(feature = "spectral")]
        {
            self.radiance
                .eval_at(&Point2f::origin(), &rec.ref_its.wavelengths)
        }
    }

    fn pdf_direct(&self, _direct_light_rec: &DirectLightRecord, _scene: &Scene) -> SpectralPdf {
        SpectralPdf::from(1.0)
    }

    #[allow(unused_variables)]
    fn eval_position(&self, _emit_pos_rec: &PositionRecord, ray: &Ray) -> Spectrum {
        // A directional emitter can only be sampled as it is located at infinity.
        Spectrum::zero()
    }

    #[allow(unreachable_code)]
    fn sample_position(&self, _sample: Vector2f, _scene: &Scene) -> PositionRecord {
        // Not used yet for distant lights
        unreachable!();

        let dir = self.direction.normalize();

        PositionRecord {
            pos: self.scene_center.unwrap() + dir * self.scene_radius.unwrap(),
            n: -dir,
            pdf: Float::from(1.0),
            measure: Measure::Dirac,
        }
    }

    #[allow(unreachable_code)]
    fn pdf_position(&self, _pos_sample: &mut PositionRecord, _scene: &Scene) -> SpectralPdf {
        // Not used yet for distant lights
        unreachable!();

        _pos_sample.pdf = Float::from(1.0);
        _pos_sample.measure = Measure::Dirac;
        SpectralPdf::from(1.0)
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
        base::configparsing::ui::{update_on_drag_or_lost_focus, ConfigurableUi, UpdateWith},
        scene::SceneEdit,
    };

    impl UpdateWith<DirectionalEmitterConfig> for DirectionalEmitter {}

    impl ConfigurableUi for DirectionalEmitterConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::Context,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut should_update = false;
            egui::CollapsingHeader::new("Directional Light Emitter")
                .id_source(self.id)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("radiance");
                        if self.radiance.configurable_ui(ui, ctx, scene_edits) {
                            should_update = true;
                        }
                    });

                    ui.horizontal(|ui| {
                        ui.label("direction");
                        update_on_drag_or_lost_focus(
                            ui.add(
                                egui::DragValue::new(&mut self.direction[0])
                                    .speed(0.1)
                                    .prefix("x: "),
                            ),
                            &mut should_update,
                        );

                        update_on_drag_or_lost_focus(
                            ui.add(
                                egui::DragValue::new(&mut self.direction[1])
                                    .speed(0.1)
                                    .prefix("y: "),
                            ),
                            &mut should_update,
                        );

                        update_on_drag_or_lost_focus(
                            ui.add(
                                egui::DragValue::new(&mut self.direction[2])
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
