pub mod multilayeredfast;
pub mod multilayeredref;

use crate::{
    base::{
        configparsing::variants::{array2f_or_float, texture_or_reflectance_spectrum},
        spectrum::SpectrumType,
        vector::{Color3f, Vector2f},
    },
    gen_struct_config,
    textures::{
        constantspectrum::SpectrumDisplayMode, ConstantSpectrumConfig, Texture, TextureConfig,
    },
};

pub use self::multilayeredfast::*;
pub use self::multilayeredref::*;

#[derive(Debug, Clone)]
/// A structure to hold a thin film layer
pub struct BsdfLayer {
    pub eta: Texture,
    pub kappa: Texture,
    pub alpha: Vector2f,
}

gen_struct_config!(BsdfLayerConfig for BsdfLayer, {
    #[serde(deserialize_with = "array2f_or_float")]
    alpha: Vector2f = Vector2f::new(0.1,0.1),
    #[serde(deserialize_with = "texture_or_reflectance_spectrum")]
    eta: TextureConfig =  ConstantSpectrumConfig::new(Color3f::repeat(0.0),SpectrumType::Reflectance, SpectrumDisplayMode::Raw).into(),
    #[serde(deserialize_with = "texture_or_reflectance_spectrum")]
    kappa: TextureConfig = ConstantSpectrumConfig::new(Color3f::repeat(1.0),SpectrumType::Reflectance, SpectrumDisplayMode::Raw).into(),
});

impl From<BsdfLayerConfig> for BsdfLayer {
    fn from(config: BsdfLayerConfig) -> Self {
        BsdfLayer {
            eta: config.eta.into(),
            kappa: config.kappa.into(),
            alpha: config.alpha,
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

    impl UpdateWith<BsdfLayerConfig> for BsdfLayer {}

    impl ConfigurableUi for BsdfLayerConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::Context,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label("roughness (alpha)");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.alpha[0])
                                .speed(0.0005)
                                .clamp_range(0.0001..=10.0)
                                .prefix("x: "),
                        ),
                        &mut update_parent,
                    );
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.alpha[1])
                                .speed(0.0005)
                                .clamp_range(0.0001..=10.0)
                                .prefix("y: "),
                        ),
                        &mut update_parent,
                    );
                });
                ui.separator();

                ui.horizontal(|ui| {
                    ui.label("eta");
                    if self.eta.configurable_ui(ui, ctx, scene_edits) {
                        update_parent = true;
                    }
                });

                ui.separator();

                ui.horizontal(|ui| {
                    ui.label("kappa");
                    if self.kappa.configurable_ui(ui, ctx, scene_edits) {
                        update_parent = true;
                    }
                });
            });

            update_parent
        }
    }
}
