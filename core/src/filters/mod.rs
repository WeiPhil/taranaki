pub mod gaussian;
pub mod mean;

use crate::{
    base::{
        configparsing::{Configurable, TnkiConfigId},
        Float,
    },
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

impl Configurable for RecFilterConfig {
    fn id(&self) -> TnkiConfigId {
        match &self {
            RecFilterConfig::Mean(config) => config.id(),
            RecFilterConfig::Gaussian(config) => config.id(),
        }
    }
}

#[cfg(feature = "gui")]
mod gui {

    #[derive(PartialEq, Clone)]
    enum RecFilterType {
        Mean,
        Gaussian,
    }

    use super::*;

    use crate::{base::configparsing::ui::ConfigurableUi, scene::SceneEdit};

    use std::collections::HashMap;

    impl ConfigurableUi for RecFilterConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.set_width(ui.available_width());
            ui.vertical_centered_justified(|ui| {
                let filter_initial_type;
                match self {
                    RecFilterConfig::Mean(config) => {
                        filter_initial_type = RecFilterType::Mean;
                        egui::CollapsingHeader::new("Mean Filter")
                            .id_source(config.id())
                            .show(ui, |ui| {
                                update_parent =
                                    config.configurable_ui(ui, ctx, scene_edits) || update_parent;
                            });
                    }
                    RecFilterConfig::Gaussian(config) => {
                        filter_initial_type = RecFilterType::Gaussian;
                        egui::CollapsingHeader::new("Gaussian Filter")
                            .id_source(config.id())
                            .show(ui, |ui| {
                                update_parent =
                                    config.configurable_ui(ui, ctx, scene_edits) || update_parent;
                            });
                    }
                };

                let mut filter_replace = filter_initial_type.clone();

                egui::ComboBox::from_id_source(format!("combobox : {:?}", self.id()))
                    .selected_text("Replace Filter")
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut filter_replace, RecFilterType::Mean, "Mean");
                        ui.selectable_value(
                            &mut filter_replace,
                            RecFilterType::Gaussian,
                            "Gaussian",
                        );
                    });

                if filter_replace != filter_initial_type {
                    *self = match filter_replace {
                        RecFilterType::Mean => RecFilterConfig::Mean(MeanConfig::default()),
                        RecFilterType::Gaussian => {
                            RecFilterConfig::Gaussian(GaussianConfig::default())
                        }
                    };
                    update_parent = true;
                }
            });

            update_parent
        }
    }
}
