pub mod homogeneous;

use crate::{
    base::configparsing::{Configurable, TnkiConfigId},
    gen_enum_config,
    phases::PhaseFunction,
};

use self::homogeneous::*;

#[enum_dispatch(MediumInterface)]
#[derive(Debug, Clone)]
pub enum Medium {
    Homogeneous(Homogeneous),
}

gen_enum_config!(MediumConfig for Medium, {
    Homogeneous as "homogeneous" : HomogeneousConfig,
});

#[enum_dispatch]
pub trait MediumInterface {
    fn phase_function(&self) -> &PhaseFunction;
}

impl Configurable for MediumConfig {
    fn id(&self) -> TnkiConfigId {
        match &self {
            MediumConfig::Homogeneous(config) => config.id(),
        }
    }
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;

    use crate::{base::configparsing::ui::ConfigurableUi, scene::SceneEdit};

    use std::collections::HashMap;

    impl ConfigurableUi for MediumConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.set_width(ui.available_width());
            ui.vertical_centered_justified(|ui| {
                match self {
                    MediumConfig::Homogeneous(config) => {
                        egui::CollapsingHeader::new("Homogeneous Volume")
                            .id_source(config.id())
                            .show(ui, |ui| {
                                if config.configurable_ui(ui, ctx, scene_edits) {
                                    update_parent = true;
                                }
                            });
                    }
                };
            });

            update_parent
        }
    }
}
