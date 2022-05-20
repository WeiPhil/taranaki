pub mod gaussian;
pub mod mean;

use crate::{
    base::{Float, ScalarFloat},
    gen_enum_config,
};

use self::{gaussian::*, mean::*};

#[enum_dispatch(RecFilterInterface)]
#[derive(Debug, Clone)]
pub enum RecFilter {
    Mean(Mean),
    Gaussian(Gaussian),
}

gen_enum_config!(RecFilterConfig for RecFilter, {
    Mean as "mean" : MeanConfig,
    Gaussian as "gaussian" : GaussianConfig,
});

impl Default for RecFilterConfig {
    fn default() -> Self {
        RecFilterConfig::Gaussian(GaussianConfig::default())
    }
}

#[enum_dispatch]
pub trait RecFilterInterface {
    /**
     * Assuming separable and radially symmetric filters evaluate
     * the filter at a distance d from a pixel's coordinate (x or y)
     */
    fn eval(&self, d: Float) -> Float;

    /// Returns the radius of the underlying filter
    fn radius(&self) -> Float;
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;

    use crate::{
        base::configparsing::{ui::ConfigurableUi, Configurable, TnkiConfigId},
        enum_config_collapsing_header_configurable_uis,
        scene::SceneEdit,
        selectable_enum_config_types,
    };

    use std::collections::HashMap;

    impl ConfigurableUi for RecFilterConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::Context,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.set_width(ui.available_width());
            ui.vertical_centered_justified(|ui| {
                let mut filter_replace = None;

                enum_config_collapsing_header_configurable_uis!(
                    self,
                    ui,
                    ctx,
                    scene_edits,
                    update_parent,
                    RecFilterConfig,
                    RecFilterType,
                    [Mean, Gaussian]
                );

                egui::ComboBox::from_id_source(format!("combobox : {:?}", self.id()))
                    .selected_text("Replace Filter")
                    .show_ui(ui, |ui| {
                        selectable_enum_config_types!(
                            ui,
                            filter_replace,
                            RecFilterType,
                            [Mean, Gaussian]
                        );
                    });

                if let Some(filter_type) = filter_replace {
                    *self = filter_type.into_default_config();
                    update_parent = true;
                }
            });

            update_parent
        }
    }
}
