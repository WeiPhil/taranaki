pub mod iridescentconductor;
pub mod iridescentdielectric;
pub mod multiiridescentdielectric;
pub mod roughiridescentconductor;
pub mod roughiridescentdielectric;
pub mod roughmultiiridescentdielectric;

use crate::{base::ScalarFloat, gen_struct_config};

pub use self::{
    iridescentconductor::*, iridescentdielectric::*, multiiridescentdielectric::*,
    roughiridescentconductor::*, roughiridescentdielectric::*, roughmultiiridescentdielectric::*,
};

#[derive(Debug, Clone)]
/// A structure to hold a thin film layer
pub struct ThinFilmLayer {
    /// Index of refraction
    pub eta: ScalarFloat,
    /// Thickness of the thin film layer (in nanometers)
    pub thickness: ScalarFloat,
}

gen_struct_config!(ThinFilmLayerConfig for ThinFilmLayer, {
    // Index of refraction of air
    eta: ScalarFloat = 1.000277,
    thickness: ScalarFloat = 0.0,
});

impl From<ThinFilmLayerConfig> for ThinFilmLayer {
    fn from(config: ThinFilmLayerConfig) -> ThinFilmLayer {
        ThinFilmLayer {
            eta: config.eta,
            thickness: config.thickness,
        }
    }
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;
    use crate::{
        base::configparsing::{
            ui::{update_on_drag_or_lost_focus, ConfigurableUi, UpdateWith},
            TnkiConfigId,
        },
        scene::SceneEdit,
    };
    use std::collections::HashMap;

    impl UpdateWith<ThinFilmLayerConfig> for ThinFilmLayer {}

    impl ConfigurableUi for ThinFilmLayerConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::Context,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;
            ui.horizontal(|ui| {
                ui.label("eta");
                update_on_drag_or_lost_focus(
                    ui.add(egui::DragValue::new(&mut self.eta).speed(0.1)),
                    &mut update_parent,
                );
                ui.label("thickness");
                update_on_drag_or_lost_focus(
                    ui.add(egui::DragValue::new(&mut self.thickness).speed(1)),
                    &mut update_parent,
                );
            });

            update_parent
        }
    }
}
