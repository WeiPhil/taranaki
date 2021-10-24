use super::BsdfInterface;

use crate::{
    base::records::{BsdfLobe, BsdfRecord, Measure},
    base::{
        configparsing::{variants::texture_or_reflectance_spectrum, Configurable, TnkiConfigId},
        frame::Frame,
        optics::{fresnel_complex_exact, reflect},
        spectrum::{rgb::RgbSpectrum, SpectralPdf, Spectrum, Zero},
        vector::*,
    },
    gen_struct_config,
    samplers::Sampler,
    test_sample_and_pdf_consistent, test_sample_equal_eval_over_pdf,
    textures::{Texture, TextureConfig, TextureInterface},
};
use std::fmt::Debug;
#[derive(Debug, Clone)]
pub struct Conductor {
    /// Relative index of refraction eta = n_t / n_i
    eta: Texture,
    /// Extinction coefficient kappa = k_t / n_i
    kappa: Texture,
    /// A unique id in sync with the associated configuration
    config_id: TnkiConfigId,
}

gen_struct_config!(ConductorConfig for Conductor, {
    #[serde(deserialize_with = "texture_or_reflectance_spectrum")]
    eta: TextureConfig where "default_eta" = TextureConfig::from(RgbSpectrum::Reflectance{ rgb : Color3f::zeros()}),
    #[serde(deserialize_with = "texture_or_reflectance_spectrum")]
    kappa: TextureConfig where "default_kappa" = TextureConfig::from(RgbSpectrum::Reflectance{ rgb : Color3f::repeat(1.0)}),

});

impl Conductor {
    pub fn new(config: ConductorConfig) -> Conductor {
        let config_id = config.id();
        Conductor {
            eta: config.eta.into(),
            kappa: config.kappa.into(),
            config_id,
        }
    }
}

impl BsdfInterface for Conductor {
    fn sample(&self, bsdf_rec: &mut BsdfRecord, _sampler: &mut Sampler) -> Spectrum {
        // Check that we are on the correct side of the hemisphere
        if Frame::cos_theta(&bsdf_rec.wi) <= 0.0 {
            Spectrum::zero()
        } else {
            bsdf_rec.wo = Some(reflect(&bsdf_rec.wi));
            bsdf_rec.sampled_lobe = BsdfLobe::DIRAC_REFLECTION;
            bsdf_rec.eta = 1.0;
            bsdf_rec.measure = Measure::Dirac;
            fresnel_complex_exact(
                Frame::cos_theta(&bsdf_rec.wi),
                &self.eta.eval(bsdf_rec.its),
                &self.kappa.eval(bsdf_rec.its),
            )
        }
    }

    fn eval(&self, bsdf_rec: &BsdfRecord) -> Spectrum {
        let wo = &bsdf_rec
            .wo
            .expect("Cannot evaluate the record for an unkown outgoing direction");

        // The evaluation can only be non-zero if we explicitely requested for the discrete measure
        if bsdf_rec.measure != Measure::Dirac
            || Frame::cos_theta(&bsdf_rec.wi) <= 0.0
            || Frame::cos_theta(wo) <= 0.0
            || (reflect(&bsdf_rec.wi).dot(wo) - 1.0).abs() > 1e-3
        {
            Spectrum::zero()
        } else {
            fresnel_complex_exact(
                Frame::cos_theta(&bsdf_rec.wi),
                &self.eta.eval(bsdf_rec.its),
                &self.kappa.eval(bsdf_rec.its),
            )
        }
    }

    fn pdf(&self, bsdf_rec: &BsdfRecord) -> SpectralPdf {
        let wo = &bsdf_rec
            .wo
            .expect("Cannot evaluate the record for an unkown outgoing direction");

        // The pdf can only be non-zero if we explicitely requested for the discrete measure
        if bsdf_rec.measure != Measure::Dirac
            || Frame::cos_theta(&bsdf_rec.wi) <= 0.0
            || Frame::cos_theta(wo) <= 0.0
            || (reflect(&bsdf_rec.wi).dot(wo) - 1.0).abs() > 1e-3
        {
            SpectralPdf::zero()
        } else {
            SpectralPdf::from(1.0)
        }
    }

    fn sample_and_pdf(
        &self,
        bsdf_rec: &mut BsdfRecord,
        _sampler: &mut Sampler,
    ) -> (Spectrum, SpectralPdf) {
        // Check that we are on the correct side of the hemisphere
        if Frame::cos_theta(&bsdf_rec.wi) <= 0.0 {
            (Spectrum::zero(), SpectralPdf::zero())
        } else {
            bsdf_rec.wo = Some(reflect(&bsdf_rec.wi));
            bsdf_rec.sampled_lobe = BsdfLobe::DIRAC_REFLECTION;
            bsdf_rec.eta = 1.0;
            bsdf_rec.measure = Measure::Dirac;
            (
                fresnel_complex_exact(
                    Frame::cos_theta(&bsdf_rec.wi),
                    &self.eta.eval(bsdf_rec.its),
                    &self.kappa.eval(bsdf_rec.its),
                ),
                SpectralPdf::from(1.0),
            )
        }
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
        base::{configparsing::ui::ConfigurableUi, spectrum::rgb::RgbSpectrum},
        scene::SceneEdit,
    };
    use std::collections::HashMap;

    impl ConfigurableUi for ConductorConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::CtxRef,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label("eta");
                    match &mut self.eta {
                        TextureConfig::Constant(config) => match &mut config.value {
                            RgbSpectrum::Reflectance { rgb } => {
                                if ui.color_edit_button_rgb(&mut rgb.data.0[0]).changed() {
                                    update_parent = true;
                                }
                            }
                            RgbSpectrum::Illuminant { rgb } => {
                                if ui.color_edit_button_rgb(&mut rgb.data.0[0]).changed() {
                                    update_parent = true;
                                }
                            }
                        },
                        _ => {
                            ui.label("todo");
                        }
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("kappa");
                    match &mut self.kappa {
                        TextureConfig::Constant(config) => match &mut config.value {
                            RgbSpectrum::Reflectance { rgb } => {
                                if ui.color_edit_button_rgb(&mut rgb.data.0[0]).changed() {
                                    update_parent = true;
                                }
                            }
                            RgbSpectrum::Illuminant { rgb } => {
                                if ui.color_edit_button_rgb(&mut rgb.data.0[0]).changed() {
                                    update_parent = true;
                                }
                            }
                        },
                        _ => {
                            ui.label("todo");
                        }
                    }
                });
            });
            update_parent
        }
    }
}

test_sample_equal_eval_over_pdf!(Conductor, ConductorConfig::default(), 1000);
test_sample_and_pdf_consistent!(Conductor, ConductorConfig::default(), 1000);
