pub mod iridescentconductor;
pub mod iridescentdielectric;
pub mod multiiridescentdielectric;
pub mod roughiridescentconductor;
pub mod roughiridescentdielectric;
pub mod roughmultiiridescentdielectric;

use crate::{base::Float, gen_struct_config};

pub use self::{
    iridescentconductor::*, iridescentdielectric::*, multiiridescentdielectric::*,
    roughiridescentconductor::*, roughiridescentdielectric::*, roughmultiiridescentdielectric::*,
};

#[derive(Debug, Clone)]
/// A structure to hold a thin film layer
pub struct ThinFilmLayer {
    /// Index of refraction
    pub eta: Float,
    /// Thickness of the thin film layer (in nanometers)
    pub thickness: Float,
}

gen_struct_config!(ThinFilmLayerConfig for ThinFilmLayer, {
    // Index of refraction of air
    eta: Float where "default_eta" = 1.000277,
    thickness: Float where "default_thickness" = 0.0,
});

impl ThinFilmLayer {
    pub fn new(config: ThinFilmLayerConfig) -> Self {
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
            ui::{update_on_drag_or_lost_focus, ConfigurableUi},
            TnkiConfigId,
        },
        scene::SceneEdit,
    };
    use std::collections::HashMap;

    impl ConfigurableUi for ThinFilmLayerConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::CtxRef,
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
