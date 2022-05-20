pub mod bitmap;
pub mod checkerboard;
pub mod constantspectrum;

use crate::{
    base::{records::ItsRecord, spectrum::Spectrum, vector::*},
    gen_enum_config,
};
pub use bitmap::{BitmapTexture, BitmapTextureConfig};
pub use checkerboard::{CheckerboardTexture, CheckerboardTextureConfig};
pub use constantspectrum::{ConstantSpectrum, ConstantSpectrumConfig};

#[cfg(feature = "spectral")]
use crate::base::spectrum::SampledWavelengths;

#[enum_dispatch(TextureInterface)]
#[derive(Debug, Clone)]
pub enum Texture {
    ConstantSpectrum,
    CheckerboardTexture,
    BitmapTexture,
}

gen_enum_config!(TextureConfig for Texture, {
    ConstantSpectrum as "constant" : ConstantSpectrumConfig,
    CheckerboardTexture as "checkerboard" : CheckerboardTextureConfig,
    BitmapTexture as "bitmap" : BitmapTextureConfig,
});

impl Default for TextureConfig {
    fn default() -> Self {
        TextureConfig::ConstantSpectrum(ConstantSpectrumConfig::default())
    }
}

#[enum_dispatch]
pub trait TextureInterface {
    /// Evaluates the underlying texture at a the given intersection
    fn eval(&self, its: &ItsRecord) -> Spectrum;

    /// Evaluates the underlying texture at a the given texture coordinate
    #[cfg(feature = "rgb")]
    fn eval_at(&self, uv: &Point2f) -> Spectrum;

    /// Evaluates the underlying texture at a the given texture coordinate and wavelengths
    #[cfg(feature = "spectral")]
    fn eval_at(&self, uv: &Point2f, wavelengths: &SampledWavelengths) -> Spectrum;

    /// Evaluates the raw underlying data as a vector of three floats at the given texture coordinate
    /// ( This is usefull when using normal maps or bump maps for example)
    fn eval_float3(&self, uv: &Point2f) -> Vector3f;

    /// Returns the mean value of the texture assuming elements of the texture to be vector of three floats
    /// TODO: Remove when the roughplastic doesn't need this anymore
    fn mean_float3(&self) -> Vector3f;
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;
    use crate::{
        base::configparsing::{ui::ConfigurableUi, Configurable, TnkiConfigId},
        enum_config_configurable_uis,
        scene::SceneEdit,
        selectable_enum_config_types,
    };
    use std::collections::HashMap;

    impl ConfigurableUi for TextureConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::Context,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.vertical(|ui| {
                let mut texture_replace = None;

                egui::ComboBox::from_id_source(format!("combobox : {:?}", self.id()))
                    .selected_text(self.enum_type().to_string())
                    .show_ui(ui, |ui| {
                        selectable_enum_config_types!(
                            ui,
                            texture_replace,
                            TextureType,
                            [ConstantSpectrum, CheckerboardTexture, BitmapTexture]
                        );
                    });

                ui.horizontal(|ui| {
                    enum_config_configurable_uis!(
                        self,
                        ui,
                        ctx,
                        scene_edits,
                        update_parent,
                        TextureConfig,
                        TextureType,
                        [ConstantSpectrum, CheckerboardTexture, BitmapTexture]
                    );
                });

                if let Some(texture_type) = texture_replace {
                    *self = texture_type.into_default_config();
                    update_parent = true;
                }
            });

            update_parent
        }
    }
}
