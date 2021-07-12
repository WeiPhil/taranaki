use std::collections::HashMap;

use crate::scene::SceneEdit;

use super::TnkiConfigId;

/// A trait that can be implemented to provide a configurable user interface when a gui is used
pub trait ConfigurableUi {
    /// Updates the ui and the passed scene file if the configuration changed.
    /// If the return value is true the caller needs to update the scene because of the change
    /// This is helpfull when the caller has control over the underlying data, e.g. a BsdfInterface
    fn configurable_ui(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::CtxRef,
        scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
    ) -> bool;
}

/// A helper function to handle responses in the ui. It sets the update_parent to true
/// if the widget was either dragged or we lost focus (finished typing, clicked somewhere else)
#[inline(always)]
pub fn update_on_drag_or_lost_focus(response: egui::Response, update_parent: &mut bool) {
    if (response.dragged() && response.changed()) || response.lost_focus() {
        *update_parent = true;
    }
}
