pub mod iridescentconductor;
pub mod iridescentdielectric;
pub mod multiiridescentdielectric;
pub mod roughiridescentconductor;
pub mod roughiridescentdielectric;
pub mod roughmultiiridescentdielectric;

use crate::{
    base::{configparsing::UpdateWith, Float},
    gen_struct_config,
};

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
    eta: Float = 1.000277,
    thickness: Float = 0.0,
});

impl From<ThinFilmLayerConfig> for ThinFilmLayer {
    fn from(config: ThinFilmLayerConfig) -> ThinFilmLayer {
        ThinFilmLayer {
            eta: config.eta,
            thickness: config.thickness,
        }
    }
}
impl UpdateWith<ThinFilmLayerConfig> for ThinFilmLayer {}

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
