use super::BsdfInterface;

use crate::{
    base::records::{BsdfLobe, BsdfRecord},
    base::{
        bitmap::DataFormat,
        configparsing::{variants::texture_or_reflectance_spectrum, Configurable, TnkiConfigId},
        spectrum::{rgb::RgbSpectrum, SpectralPdf, Spectrum},
        vector::Color3f,
        Float,
    },
    gen_struct_config,
    samplers::Sampler,
    textures::{Texture, TextureConfig},
};

use std::fmt::Debug;
#[derive(Debug, Clone)]
pub struct MultiIridescent {
    /// External index of refraction
    eta_ext: Float,
    /// Index of refraction of the thin-film (real only)
    eta_film: Float,
    /// Thin-film thickness (in nanometer)
    film_thickness: Float,
    /// Index of refraction of the base layer (real part)
    eta_base: Texture,
    /// Index of refraction of the base layer (imaginary part)
    kappa_base: Texture,
    /// A unique id in sync with the associated configuration
    config_id: TnkiConfigId,
}

gen_struct_config!(MultiIridescentConfig for MultiIridescent, {
    eta_ext: Float where "default_eta_ext" = 1.0,
    eta_film: Float where "default_eta_film" = 1.0,
    film_thickness: Float where "default_film_thickness" = 400.0,
    #[serde(deserialize_with = "texture_or_reflectance_spectrum")]
    eta_base: TextureConfig where "default_eta_base" = TextureConfig::from(RgbSpectrum::Reflectance{ rgb : Color3f::zeros()}),
    #[serde(deserialize_with = "texture_or_reflectance_spectrum")]
    kappa_base: TextureConfig where "default_kappa_base" = TextureConfig::from(RgbSpectrum::Reflectance{ rgb : Color3f::repeat(1.0)}),
});

impl MultiIridescent {
    pub fn new(mut config: MultiIridescentConfig) -> MultiIridescent {
        let config_id = config.id();

        // Set the data format to reflectance data for both kappa and eta if not specified
        if let TextureConfig::Bitmap(config) = &mut config.eta_base {
            if let DataFormat::Auto = config.format {
                config.format = DataFormat::ReflectanceRgb;
            }
        }
        if let TextureConfig::Bitmap(config) = &mut config.kappa_base {
            if let DataFormat::Auto = config.format {
                config.format = DataFormat::ReflectanceRgb;
            }
        }

        MultiIridescent {
            eta_ext: config.eta_ext,
            eta_film: config.eta_film,
            film_thickness: config.film_thickness,
            eta_base: config.eta_base.into(),
            kappa_base: config.kappa_base.into(),
            config_id,
        }
    }
}

impl BsdfInterface for MultiIridescent {
    fn sample(&self, _bsdf_rec: &mut BsdfRecord, _sampler: &mut Sampler) -> Spectrum {
        todo!()
    }

    fn eval(&self, _bsdf_rec: &BsdfRecord) -> Spectrum {
        todo!()
    }

    fn pdf(&self, _bsdf_rec: &BsdfRecord) -> SpectralPdf {
        todo!()
    }

    fn sample_and_pdf(
        &self,
        _bsdf_rec: &mut BsdfRecord,
        _sampler: &mut Sampler,
    ) -> (Spectrum, SpectralPdf) {
        todo!()
    }

    fn lobes(&self) -> BsdfLobe {
        BsdfLobe::DIRAC_REFLECTION | BsdfLobe::FRONT_SIDE
    }

    fn config_id(&self) -> TnkiConfigId {
        self.config_id
    }
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;
    use crate::{
        base::configparsing::ui::{update_on_drag_or_lost_focus, ConfigurableUi},
        scene::SceneEdit,
    };
    use std::collections::HashMap;

    impl ConfigurableUi for MultiIridescentConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::CtxRef,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label("eta exterior (constant spectrum)");
                    update_on_drag_or_lost_focus(
                        ui.add(egui::DragValue::new(&mut self.eta_ext).speed(0.1)),
                        &mut update_parent,
                    );
                });
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label("eta film(constant spectrum)");
                    update_on_drag_or_lost_focus(
                        ui.add(egui::DragValue::new(&mut self.eta_film).speed(0.1)),
                        &mut update_parent,
                    );
                });
                ui.horizontal(|ui| {
                    ui.label("film thickness(constant spectrum)");
                    update_on_drag_or_lost_focus(
                        ui.add(egui::DragValue::new(&mut self.film_thickness).speed(0.1)),
                        &mut update_parent,
                    );
                });
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label("eta base(constant spectrum)");
                    use crate::textures::constant::ConstantConfig;
                    let eta_base_const = &mut match &mut self.eta_base {
                        TextureConfig::Constant(ConstantConfig { value, .. }) => match value {
                            RgbSpectrum::Reflectance { rgb } => rgb[0],
                            RgbSpectrum::Illuminant { rgb } => rgb[0],
                        },
                        TextureConfig::Checkerboard(_) => 0.0,
                        TextureConfig::Bitmap(_) => 0.0,
                    };

                    update_on_drag_or_lost_focus(
                        ui.add(egui::DragValue::new(eta_base_const).speed(0.1)),
                        &mut update_parent,
                    );
                    self.eta_base = TextureConfig::from(RgbSpectrum::Reflectance {
                        rgb: Color3f::repeat(*eta_base_const),
                    })
                });

                ui.horizontal(|ui| {
                    ui.label("kappa base(constant spectrum)");
                    use crate::textures::constant::ConstantConfig;
                    let kappa_base_const = &mut match &mut self.kappa_base {
                        TextureConfig::Constant(ConstantConfig { value, .. }) => match value {
                            RgbSpectrum::Reflectance { rgb } => rgb[0],
                            RgbSpectrum::Illuminant { rgb } => rgb[0],
                        },
                        TextureConfig::Checkerboard(_) => 0.0,
                        TextureConfig::Bitmap(_) => 0.0,
                    };
                    update_on_drag_or_lost_focus(
                        ui.add(egui::DragValue::new(kappa_base_const).speed(0.1)),
                        &mut update_parent,
                    );

                    self.kappa_base = TextureConfig::from(RgbSpectrum::Reflectance {
                        rgb: Color3f::repeat(*kappa_base_const),
                    })
                });
            });
            update_parent
        }
    }
}
