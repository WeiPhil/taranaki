pub mod perspective;
pub mod thinlens;

pub use perspective::*;
pub use thinlens::*;

use crate::base::configparsing::{Configurable, TnkiConfigId};
use crate::base::spectrum::Spectrum;
use crate::{base::ray::Ray, samplers::Sampler};
use crate::{base::vector::Point2f, film::Film, gen_enum_config};

/// A generic Sensor enum to store concrete types that implement the SensorInterface trait
#[enum_dispatch(SensorInterface)]
#[derive(Debug, Clone)]
pub enum Sensor {
    Perspective(Perspective),
    Thinlens(Thinlens),
}

gen_enum_config!(SensorConfig for Sensor, {
    Perspective as "perspective" : PerspectiveConfig,
    Thinlens as "thinlens" : ThinlensConfig,
});

impl Default for SensorConfig {
    fn default() -> Self {
        SensorConfig::Perspective(PerspectiveConfig::default())
    }
}

#[enum_dispatch]
pub trait SensorInterface {
    /// Samples a ray from the sensor
    fn sample_ray(&self, pixel_pos: Point2f, sampler: &mut Sampler) -> (Ray, Spectrum);

    /// Returns an reference to the sensor's film
    fn film(&self) -> &Film;

    /// Returns a mutable reference to the sensor's film
    fn film_mut(&mut self) -> &mut Film;
}

#[cfg(feature = "gui")]
mod gui {

    #[derive(PartialEq, Clone)]
    enum SensorType {
        Perspective,
        Thinlens,
    }

    use super::*;

    use crate::{
        base::configparsing::ui::ConfigurableUi,
        scene::{Scene, SceneEdit},
    };

    use std::collections::HashMap;

    impl ConfigurableUi for SensorConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            ui.set_width(ui.available_width());
            ui.vertical_centered_justified(|ui| {
                match self {
                    SensorConfig::Perspective(config) => {
                        egui::CollapsingHeader::new("Perspective Camera")
                            .default_open(true)
                            .id_source(config.id())
                            .show(ui, |ui| {
                                config.configurable_ui(ui, ctx, scene_edits);
                            });
                    }
                    SensorConfig::Thinlens(config) => {
                        egui::CollapsingHeader::new("Thinlens Camera")
                            .default_open(true)
                            .id_source(config.id())
                            .show(ui, |ui| {
                                config.configurable_ui(ui, ctx, scene_edits);
                            });
                    }
                };
                let mut sensor_replace = None;

                egui::ComboBox::from_id_source(format!("combobox : {:?}", self.id()))
                    .selected_text("Replace Sensor")
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut sensor_replace,
                            Some(SensorType::Perspective),
                            "Perspective",
                        );
                        ui.selectable_value(
                            &mut sensor_replace,
                            Some(SensorType::Thinlens),
                            "Thinlens",
                        );
                    });

                if let Some(sensor_type) = sensor_replace {
                    let new_default_sensor: SensorConfig = match sensor_type {
                        SensorType::Perspective => PerspectiveConfig::default().into(),
                        SensorType::Thinlens => ThinlensConfig::default().into(),
                    };
                    let new_default_sensor_clone = new_default_sensor.clone();
                    self.replace_with(new_default_sensor);
                    scene_edits.insert(
                        new_default_sensor_clone.id(),
                        Box::new(move |scene: &mut Scene| {
                            scene.replace_sensor(new_default_sensor_clone)
                        }),
                    );
                }
            });

            false
        }
    }
}
