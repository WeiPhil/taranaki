use std::fmt::Debug;

use crate::{
    accel::ShapeKey,
    base::configparsing::variants::texture_or_illuminant_spectrum,
    base::Float,
    base::{
        bitmap::DataFormat,
        configparsing::TnkiConfigId,
        ray::Ray,
        spectrum::{rgb::RgbSpectrum, SpectralPdf, Spectrum, Zero},
        vector::*,
    },
    base::{
        configparsing::Configurable,
        records::{DirectLightRecord, Measure, PositionRecord},
    },
    emitters::EmitterInterface,
    gen_struct_config,
    scene::Scene,
    shapes::{Shape, ShapeInterface},
    textures::Texture,
    textures::TextureConfig,
    textures::TextureInterface,
};

#[derive(Clone)]
pub struct Collimated {
    radiance: Texture,
    exponent: Float,
    shape: ShapeKey,
    config_id: TnkiConfigId,
}

gen_struct_config!(CollimatedConfig for Collimated, {
    exponent: Float = 2.0,
    #[serde(skip)]
    shape: ShapeKey = std::usize::MAX,
    #[serde(deserialize_with = "texture_or_illuminant_spectrum")]
    radiance: TextureConfig = TextureConfig::from(RgbSpectrum::Illuminant{ rgb : Color3f::repeat(1.0)}),
});

impl Collimated {
    /// Create a new area emitter with the given intensity and associated mesh
    pub fn new(mut config: CollimatedConfig) -> Collimated {
        let config_id = config.id();
        if let TextureConfig::Bitmap(config) = &mut config.radiance {
            if let DataFormat::Auto = config.format {
                config.format = DataFormat::IlluminantRgb;
            }
        }

        Collimated {
            radiance: config.radiance.into(),
            shape: config.shape,
            exponent: config.exponent,
            config_id,
        }
    }
}

impl EmitterInterface for Collimated {
    #[allow(unused_variables)]
    fn emitted_radiance(&self, ray: &Ray) -> Spectrum {
        // #[cfg(feature = "rgb")]
        // {
        //     self.radiance.eval_at(&Point2f::origin())
        // }
        // #[cfg(feature = "spectral")]
        // {
        //     self.radiance.eval_at(&Point2f::origin(), &ray.wavelengths)
        // }
        todo!()
    }

    fn eval(&self, emit_pos_rec: &PositionRecord, ray: &Ray) -> Spectrum {
        // Check that we are not on the backside of the light assuming dir to point to the light
        let cos_theta = -ray.dir.dot(&emit_pos_rec.n);
        if cos_theta > 0.0 {
            let intensity;
            #[cfg(feature = "rgb")]
            {
                intensity = self.radiance.eval_at(&Point2f::origin());
            }
            #[cfg(feature = "spectral")]
            {
                intensity = self.radiance.eval_at(&Point2f::origin(), &ray.wavelengths)
            }
            intensity * cos_theta.powf(self.exponent)
        } else {
            Spectrum::zero()
        }
    }

    /**
     *  When sampling an area light we sample a position on the shape and
     *  converts from Collimated Measure to Solid Angle measure when neeeded.
     */
    fn sample_direct(
        &self,
        rec: &mut DirectLightRecord,
        sample: Vector2f,
        scene: &Scene,
    ) -> Spectrum {
        scene.shape(self.shape).sample_direct(rec, sample);

        debug_assert_eq!(rec.measure, Measure::SolidAngle);

        let dir = rec.dir.unwrap();
        let emit_n = rec.emit_pos_rec.as_ref().unwrap().n;

        let cos_theta = -dir.dot(&emit_n);

        // Check that normals on the two surfaces point towards each other (if available) and that the pdf is non-zero
        if !rec.pdf.is_zero()
            && cos_theta > 0.0
            && rec.ref_n.map_or_else(|| true, |n| dir.dot(&n) > 0.0)
        {
            let intensity;
            #[cfg(feature = "rgb")]
            {
                intensity = self.radiance.eval_at(&Point2f::origin());
            }
            #[cfg(feature = "spectral")]
            {
                intensity = self
                    .radiance
                    .eval_at(&Point2f::origin(), &rec.ref_its.wavelengths);
            }
            intensity * cos_theta.powf(self.exponent) / rec.pdf
        } else {
            rec.pdf = SpectralPdf::zero();
            Spectrum::zero()
        }
    }

    fn pdf_direct(&self, rec: &DirectLightRecord, scene: &Scene) -> SpectralPdf {
        let dir = rec.dir.unwrap();
        let emit_n = rec.emit_pos_rec.as_ref().unwrap().n;
        // Check that normals on the two surfaces point towards each other and that the pdf is non-zero
        if dir.dot(&emit_n) < 0.0 && rec.ref_n.map_or_else(|| true, |n| dir.dot(&n) > 0.0) {
            SpectralPdf::from(scene.shape(self.shape).pdf_direct(rec))
        } else {
            SpectralPdf::zero()
        }
    }

    fn sample_position(&self, sample: Vector2f, scene: &Scene) -> PositionRecord {
        scene.shape(self.shape).sample_position(sample)
    }

    fn pdf_position(&self, pos_sample: &mut PositionRecord, scene: &Scene) -> SpectralPdf {
        SpectralPdf::from(scene.shape(self.shape).pdf_position(pos_sample))
    }

    fn shape<'a, 'b>(&'a self, scene: &'b Scene) -> Option<&'b Shape> {
        Some(scene.shape(self.shape))
    }

    fn config_id(&self) -> TnkiConfigId {
        self.config_id
    }
}

impl Debug for Collimated {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "CollimatedEmitter [ radiance = {:?}  
            shape = {:?}]",
            self.radiance, &self.shape
        )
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

    impl ConfigurableUi for CollimatedConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut should_update = false;
            egui::CollapsingHeader::new(format!("Collimated",))
                .id_source(self.id)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("exponent");
                        update_on_drag_or_lost_focus(
                            ui.add(egui::DragValue::new(&mut self.exponent).speed(0.1)),
                            &mut should_update,
                        );
                    });
                    ui.horizontal(|ui| match &mut self.radiance {
                        TextureConfig::Constant(config) => {
                            let (rgb_radiance, rgb_type) = match &mut config.value {
                                RgbSpectrum::Reflectance { rgb } => (rgb, "reflectance"),
                                RgbSpectrum::Illuminant { rgb } => (rgb, "illuminant"),
                            };
                            ui.label(format!("radiance ({})", rgb_type));
                            update_on_drag_or_lost_focus(
                                ui.add(
                                    egui::DragValue::new(&mut rgb_radiance.data.0[0][0])
                                        .speed(0.1)
                                        .prefix("r: "),
                                ),
                                &mut should_update,
                            );

                            update_on_drag_or_lost_focus(
                                ui.add(
                                    egui::DragValue::new(&mut rgb_radiance.data.0[0][1])
                                        .speed(0.1)
                                        .prefix("g: "),
                                ),
                                &mut should_update,
                            );

                            update_on_drag_or_lost_focus(
                                ui.add(
                                    egui::DragValue::new(&mut rgb_radiance.data.0[0][2])
                                        .speed(0.1)
                                        .prefix("b: "),
                                ),
                                &mut should_update,
                            );
                        }
                        _ => {
                            ui.label("todo");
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
