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
                let sensor_initial_type;
                match self {
                    SensorConfig::Perspective(config) => {
                        sensor_initial_type = SensorType::Perspective;
                        egui::CollapsingHeader::new("Perspective Camera")
                            .default_open(true)
                            .id_source(config.id())
                            .show(ui, |ui| {
                                config.configurable_ui(ui, ctx, scene_edits);
                            });
                    }
                    SensorConfig::Thinlens(config) => {
                        sensor_initial_type = SensorType::Thinlens;
                        egui::CollapsingHeader::new("Thinlens Camera")
                            .default_open(true)
                            .id_source(config.id())
                            .show(ui, |ui| {
                                config.configurable_ui(ui, ctx, scene_edits);
                            });
                    }
                };
                let mut sensor_replace = sensor_initial_type.clone();

                egui::ComboBox::from_id_source(format!("combobox : {:?}", self.id()))
                    .selected_text("Replace Sensor")
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut sensor_replace,
                            SensorType::Perspective,
                            "Perspective",
                        );
                        ui.selectable_value(&mut sensor_replace, SensorType::Thinlens, "Thinlens");
                    });

                if sensor_replace != sensor_initial_type {
                    let new_default_sensor = match sensor_replace {
                        SensorType::Perspective => {
                            SensorConfig::Perspective(PerspectiveConfig::default())
                        }
                        SensorType::Thinlens => SensorConfig::Thinlens(ThinlensConfig::default()),
                    };
                    let new_default_sensor_clone = new_default_sensor.clone();
                    if let None = scene_edits.insert(
                        self.id(),
                        Box::new(move |scene: &mut Scene, _id: TnkiConfigId| {
                            scene.replace_sensor(new_default_sensor_clone)
                        }),
                    ) {
                        *self = new_default_sensor;
                    } else {
                        warn!("[sensor] A scene edit still has to be processed, ignoring change");
                    }
                }
            });

            false
        }
    }
}
