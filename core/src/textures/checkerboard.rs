use super::{
    constantspectrum::SpectrumDisplayMode, ConstantSpectrum, ConstantSpectrumConfig,
    TextureInterface,
};
use crate::{
    base::{
        configparsing::variants::spectrum_config_or_reflectance_rgb,
        records::ItsRecord,
        spectrum::{Spectrum, SpectrumType},
        transform::{Transform2, Transform2Config},
        vector::*,
    },
    gen_struct_config,
};
use std::fmt::Debug;

#[cfg(feature = "forward_autodiff")]
use crate::base::FloatTrait;

#[cfg(feature = "spectral")]
use crate::base::spectrum::SampledWavelengths;

/// A checkerboard texture given two colors, the uv_scale defines the frequency of the pattern
/// TODO: Store spectrum representation!
#[derive(Clone, Debug)]
pub struct CheckerboardTexture {
    color0: ConstantSpectrum,
    color1: ConstantSpectrum,
    transform: Transform2,
}

gen_struct_config!(CheckerboardTextureConfig for CheckerboardTexture, {
    #[serde(deserialize_with="spectrum_config_or_reflectance_rgb")]
    color0 : ConstantSpectrumConfig = ConstantSpectrumConfig::new(Color3f::repeat(0.3),SpectrumType::Reflectance, SpectrumDisplayMode::Wheel),
    #[serde(deserialize_with="spectrum_config_or_reflectance_rgb")]
    color1 : ConstantSpectrumConfig = ConstantSpectrumConfig::new(Color3f::repeat(0.8),SpectrumType::Reflectance, SpectrumDisplayMode::Wheel),
    transform: Transform2Config = Transform2Config::default()
});

impl From<CheckerboardTextureConfig> for CheckerboardTexture {
    /// Create a new checkerboard texture from the given configuration
    fn from(config: CheckerboardTextureConfig) -> CheckerboardTexture {
        CheckerboardTexture {
            color0: config.color0.into(),
            color1: config.color1.into(),
            transform: config.transform.into(),
        }
    }
}

impl TextureInterface for CheckerboardTexture {
    fn eval(&self, its: &ItsRecord) -> Spectrum {
        #[cfg(feature = "rgb")]
        {
            self.eval_at(&its.uv)
        }
        #[cfg(feature = "spectral")]
        {
            self.eval_at(&its.uv, &its.wavelengths)
        }
    }

    #[cfg(feature = "rgb")]
    fn eval_at(&self, uv: &Point2f) -> Spectrum {
        let uv = self.transform * uv;
        if (uv.x - uv.x.floor() > 0.5) == (uv.y - uv.y.floor() > 0.5) {
            self.color0.eval_at(&uv)
        } else {
            self.color1.eval_at(&uv)
        }
    }

    #[cfg(feature = "spectral")]
    fn eval_at(&self, uv: &Point2f, wavelengths: &SampledWavelengths) -> Spectrum {
        let uv = self.transform * uv;
        if (uv.x - uv.x.floor() > 0.5) == (uv.y - uv.y.floor() > 0.5) {
            self.color0.eval_at(&uv, wavelengths)
        } else {
            self.color1.eval_at(&uv, wavelengths)
        }
    }

    fn eval_float3(&self, uv: &Point2f) -> Vector3f {
        let uv = self.transform * uv;
        if (uv.x - uv.x.floor() > 0.5) == (uv.y - uv.y.floor() > 0.5) {
            self.color0.eval_float3(&uv)
        } else {
            self.color1.eval_float3(&uv)
        }
    }

    fn mean_float3(&self) -> Vector3f {
        0.5 * self.color0.mean_float3() + self.color1.mean_float3()
    }
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;
    use crate::{
        base::configparsing::{
            ui::{ConfigurableUi, UpdateWith},
            TnkiConfigId,
        },
        scene::SceneEdit,
    };
    use std::collections::HashMap;

    impl UpdateWith<CheckerboardTextureConfig> for CheckerboardTexture {}

    impl ConfigurableUi for CheckerboardTextureConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::Context,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label("color 0");
                    if self.color0.configurable_ui(ui, ctx, scene_edits) {
                        update_parent = true;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("color 1");
                    if self.color1.configurable_ui(ui, ctx, scene_edits) {
                        update_parent = true;
                    }
                });
                ui.add_space(4.0);
                ui.group(|ui| {
                    ui.colored_label(egui::Color32::from_rgb(100, 150, 250), "\tuv_transform");
                    ui.add_space(-4.0);
                    ui.separator();
                    ui.vertical(|ui| {
                        if self.transform.configurable_ui(ui, ctx, scene_edits) {
                            update_parent = true;
                        }
                    });
                });
            });
            update_parent
        }
    }
}
