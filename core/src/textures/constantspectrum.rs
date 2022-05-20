use super::TextureInterface;
use crate::{
    base::{
        records::ItsRecord,
        spectrum::{Spectrum, SpectrumType},
        vector::*,
    },
    gen_struct_config,
};
use std::fmt::Debug;

#[cfg(feature = "spectral")]
use crate::base::spectrum::SampledWavelengths;
/// A constant spectrum texture
#[derive(Clone, Debug)]
pub struct ConstantSpectrum {
    /// The rgb triplet representing the non-uplifted stored spectrum data
    pub rgb: Color3f,
    /// The spectrum type, either reflectance or illuminant
    #[cfg(feature = "spectral")]
    spectrum_type: SpectrumType,
}

#[derive(Clone, Debug, Copy, PartialEq, Eq)]
pub enum SpectrumDisplayMode {
    Wheel,
    Raw,
}

gen_struct_config!(ConstantSpectrumConfig for ConstantSpectrum, {
    rgb : Color3f = Color3f::repeat(0.5),
    spectrum_type : SpectrumType = SpectrumType::Reflectance,
    #[serde(skip)]
    display_mode : SpectrumDisplayMode = SpectrumDisplayMode::Wheel,
});

impl From<ConstantSpectrumConfig> for ConstantSpectrum {
    /// Create a new constant spectrum
    fn from(config: ConstantSpectrumConfig) -> ConstantSpectrum {
        #[cfg(feature = "forward_autodiff")]
        {
            println!(
                "Current gradient in constant spectrum: {:?} {:?} {:?}",
                config.rgb.data.0[0][0].gradient(),
                config.rgb.data.0[0][1].gradient(),
                config.rgb.data.0[0][2].gradient()
            );
        }
        ConstantSpectrum {
            rgb: config.rgb,
            #[cfg(feature = "spectral")]
            spectrum_type: config.spectrum_type,
        }
    }
}

impl TextureInterface for ConstantSpectrum {
    #[allow(unused_variables)]
    fn eval(&self, its: &ItsRecord) -> Spectrum {
        #[cfg(feature = "rgb")]
        {
            Spectrum::from_rgb(&self.rgb)
        }
        #[cfg(feature = "spectral")]
        {
            match self.spectrum_type {
                SpectrumType::Reflectance => {
                    Spectrum::from_rgb(&self.rgb, &its.wavelengths, SpectrumType::Reflectance)
                }
                SpectrumType::Illuminant => {
                    Spectrum::from_rgb(&self.rgb, &its.wavelengths, SpectrumType::Illuminant)
                }
            }
        }
    }

    #[cfg(feature = "rgb")]
    fn eval_at(&self, _uv: &Point2f) -> Spectrum {
        Spectrum::from_rgb(&self.rgb)
    }

    #[cfg(feature = "spectral")]
    fn eval_at(&self, _uv: &Point2f, wavelengths: &SampledWavelengths) -> Spectrum {
        match self.spectrum_type {
            SpectrumType::Reflectance => {
                Spectrum::from_rgb(&self.rgb, wavelengths, SpectrumType::Reflectance)
            }
            SpectrumType::Illuminant => {
                Spectrum::from_rgb(&self.rgb, wavelengths, SpectrumType::Illuminant)
            }
        }
    }

    fn eval_float3(&self, _uv: &Point2f) -> Vector3f {
        self.rgb
    }

    fn mean_float3(&self) -> Vector3f {
        self.rgb
    }
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;
    use crate::{
        base::{
            configparsing::{
                ui::{update_on_drag_or_lost_focus, ConfigurableUi, UpdateWith},
                TnkiConfigId,
            },
            Float,
        },
        scene::SceneEdit,
    };
    use std::collections::HashMap;

    impl UpdateWith<ConstantSpectrumConfig> for ConstantSpectrum {}

    impl ConfigurableUi for ConstantSpectrumConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::Context,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.horizontal(|ui| {
                if ui
                    .button("🔃")
                    .on_hover_text("change display mode")
                    .clicked()
                {
                    self.display_mode = match self.display_mode {
                        SpectrumDisplayMode::Wheel => SpectrumDisplayMode::Raw,
                        SpectrumDisplayMode::Raw => SpectrumDisplayMode::Wheel,
                    };
                }
                let spectrum_type_str = match self.spectrum_type {
                    SpectrumType::Reflectance => "reflectance",
                    SpectrumType::Illuminant => "illuminant",
                };

                match self.display_mode {
                    SpectrumDisplayMode::Wheel => {
                        // ToDo : Update when color_edit_button_rgb handles arbitrary floating point types
                        let mut rgb_f32 = self.rgb.cast::<f32>();
                        if ui
                            .color_edit_button_rgb(&mut rgb_f32.data.0[0])
                            .on_hover_text(spectrum_type_str)
                            .changed()
                        {
                            self.rgb = rgb_f32.cast::<Float>();
                            update_parent = true
                        }
                    }
                    SpectrumDisplayMode::Raw => {
                        ui.scope(|ui| {
                            #[cfg(feature = "forward_autodiff")]
                            {
                                let has_gradient =
                                    !self.rgb.fold(true, |acc, b| acc && b.gradient().is_zero());
                                let mut set_gradient = has_gradient;
                                if ui.checkbox(&mut set_gradient, "Set gradient").changed() {
                                    self.rgb.iter_mut().for_each(|c| {
                                        c.set_gradient(if !has_gradient {
                                            [1.0].into()
                                        } else {
                                            [0.0].into()
                                        })
                                    });
                                    update_parent = true;
                                }
                            }

                            update_on_drag_or_lost_focus(
                                ui.add(
                                    egui::DragValue::new(&mut self.rgb.data.0[0][0])
                                        .speed(0.1)
                                        .prefix("r: "),
                                ),
                                &mut update_parent,
                            );
                            update_on_drag_or_lost_focus(
                                ui.add(
                                    egui::DragValue::new(&mut self.rgb.data.0[0][1])
                                        .speed(0.1)
                                        .prefix("g: "),
                                ),
                                &mut update_parent,
                            );

                            update_on_drag_or_lost_focus(
                                ui.add(
                                    egui::DragValue::new(&mut self.rgb.data.0[0][2])
                                        .speed(0.1)
                                        .prefix("b: "),
                                ),
                                &mut update_parent,
                            );
                        })
                        .response
                        .on_hover_text(spectrum_type_str);
                    }
                }
            });
            update_parent
        }
    }
}
