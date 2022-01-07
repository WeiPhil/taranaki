pub mod bitmap;
pub mod checkerboard;
pub mod constantspectrum;

use crate::base::{records::ItsRecord, spectrum::Spectrum, vector::*};
use crate::gen_enum_config;
pub use bitmap::Bitmap as BitmapTexture;
pub use bitmap::BitmapConfig as BitmapTextureConfig;
pub use checkerboard::Checkerboard as CheckerboardTexture;
pub use checkerboard::CheckerboardConfig as CheckerboardTextureConfig;
pub use constantspectrum::ConstantSpectrum;
pub use constantspectrum::ConstantSpectrumConfig;

#[cfg(feature = "spectral")]
use crate::base::spectrum::SampledWavelengths;

#[enum_dispatch(TextureInterface)]
#[derive(Debug, Clone)]
pub enum Texture {
    ConstantSpectrum(ConstantSpectrum),
    Checkerboard(CheckerboardTexture),
    Bitmap(BitmapTexture),
}

gen_enum_config!(TextureConfig for Texture, {
    ConstantSpectrum as "constant" : ConstantSpectrumConfig,
    Checkerboard as "checkerboard" : CheckerboardTextureConfig,
    Bitmap as "bitmap" : BitmapTextureConfig,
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
        scene::SceneEdit,
    };
    use std::collections::HashMap;

    #[derive(PartialEq, Clone)]
    enum TextureType {
        Constant,
        Checkerboard,
        Bitmap,
    }

    impl ConfigurableUi for TextureConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.vertical(|ui| {
                let mut texture_replace = None;

                egui::ComboBox::from_id_source(format!("combobox : {:?}", self.id()))
                    .selected_text(match &self {
                        TextureConfig::ConstantSpectrum(_) => "Constant",
                        TextureConfig::Checkerboard(_) => "Checkerboard",
                        TextureConfig::Bitmap(_) => "Bitmap",
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut texture_replace,
                            Some(TextureType::Constant),
                            "Constant",
                        );
                        ui.selectable_value(
                            &mut texture_replace,
                            Some(TextureType::Checkerboard),
                            "Checkerboard",
                        );
                        ui.selectable_value(
                            &mut texture_replace,
                            Some(TextureType::Bitmap),
                            "Bitmap",
                        );
                    });

                ui.horizontal(|ui| {
                    match self {
                        TextureConfig::ConstantSpectrum(config) => {
                            update_parent = config.configurable_ui(ui, ctx, scene_edits);
                        }
                        TextureConfig::Checkerboard(config) => {
                            update_parent = config.configurable_ui(ui, ctx, scene_edits);
                        }
                        TextureConfig::Bitmap(config) => {
                            update_parent = config.configurable_ui(ui, ctx, scene_edits);
                        }
                    };
                });

                if let Some(texture_type) = texture_replace {
                    let new_default_texture = match texture_type {
                        TextureType::Constant => ConstantSpectrumConfig::default().into(),
                        TextureType::Checkerboard => CheckerboardTextureConfig::default().into(),
                        TextureType::Bitmap => BitmapTextureConfig::default().into(),
                    };
                    self.replace_with(new_default_texture);
                    update_parent = true;
                }
            });

            update_parent
        }
    }
}
