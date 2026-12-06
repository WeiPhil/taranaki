use super::BsdfInterface;

use crate::{
    base::{
        configparsing::{variants::texture_or_reflectance_spectrum, Configurable, TnkiConfigId},
        frame::Frame,
        optics::{fresnel_complex_exact, reflect},
        records::{BsdfLobe, BsdfRecord, ItsRecord, Measure},
        spectrum::{SpectralPdf, Spectrum, SpectrumType, Zero},
        vector::*,
        Float,
    },
    gen_struct_config,
    samplers::Sampler,
    test_sample_and_pdf_consistent, test_sample_equal_eval_over_pdf,
    textures::{
        constantspectrum::SpectrumDisplayMode, ConstantSpectrumConfig, Texture, TextureConfig,
        TextureInterface,
    },
};
use std::fmt::Debug;

#[derive(Debug, Clone)]
pub struct Conductor {
    /// Relative index of refraction eta = n_t / n_i
    eta: Texture,
    /// Extinction coefficient kappa = k_t / n_i
    kappa: Texture,
    /// Optional specular reflectance multiplier
    specular_reflectance: Texture,
    /// A unique id in sync with the associated configuration
    config_id: TnkiConfigId,
}

gen_struct_config!(ConductorConfig for Conductor, {
    #[serde(deserialize_with = "texture_or_reflectance_spectrum")]
    eta: TextureConfig = ConstantSpectrumConfig::new(Color3f::repeat(0.0),SpectrumType::Reflectance, SpectrumDisplayMode::Raw).into(),
    #[serde(deserialize_with = "texture_or_reflectance_spectrum", alias = "k")]
    kappa: TextureConfig = ConstantSpectrumConfig::new(Color3f::repeat(1.0),SpectrumType::Reflectance, SpectrumDisplayMode::Raw).into(),
    #[serde(deserialize_with = "texture_or_reflectance_spectrum")]
    specular_reflectance: TextureConfig = ConstantSpectrumConfig::new(Color3f::repeat(1.0),SpectrumType::Reflectance, SpectrumDisplayMode::Wheel).into(),
});

impl From<ConductorConfig> for Conductor {
    fn from(config: ConductorConfig) -> Conductor {
        let config_id = config.id();
        Conductor {
            eta: config.eta.into(),
            kappa: config.kappa.into(),
            specular_reflectance: config.specular_reflectance.into(),
            config_id,
        }
    }
}

impl BsdfInterface for Conductor {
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
            bsdf_rec.eta = Float::from(1.0);
            bsdf_rec.measure = Measure::Dirac;
            (
                self.specular_reflectance.eval(bsdf_rec.its)
                    * fresnel_complex_exact(
                        Frame::cos_theta(&bsdf_rec.wi),
                        &self.eta.eval(bsdf_rec.its),
                        &self.kappa.eval(bsdf_rec.its),
                    ),
                SpectralPdf::from(1.0),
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
            self.specular_reflectance.eval(bsdf_rec.its)
                * fresnel_complex_exact(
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

    fn lobes(&self, _its: &ItsRecord) -> BsdfLobe {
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
        base::{
            bitmap::DataFormat,
            configparsing::ui::{ConfigurableUi, UpdateWith},
        },
        scene::SceneEdit,
    };
    use std::collections::HashMap;

    impl UpdateWith<ConductorConfig> for Conductor {
        fn update_with(&mut self, mut config: ConductorConfig) {
            if self.config_id != config.id() {
                debug!("Updating from a configurable with a distinct id!");
            }
            // Set the data format to reflectance data for both kappa and eta if not specified
            if let TextureConfig::BitmapTexture(config) = &mut config.eta {
                if let DataFormat::Auto = config.format {
                    config.format = DataFormat::ReflectanceRgb;
                }
            }
            if let TextureConfig::BitmapTexture(config) = &mut config.kappa {
                if let DataFormat::Auto = config.format {
                    config.format = DataFormat::ReflectanceRgb;
                }
            }

            self.eta.update_with(config.eta);
            self.kappa.update_with(config.kappa);
            self.specular_reflectance
                .update_with(config.specular_reflectance);
        }
    }

    impl ConfigurableUi for ConductorConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::Context,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            egui::CollapsingHeader::new("eta")
                .id_source(format!("eta_{:?}", self.id()))
                .default_open(true)
                .show(ui, |ui| {
                    if self.eta.configurable_ui(ui, ctx, scene_edits) {
                        update_parent = true;
                    }
                });

            egui::CollapsingHeader::new("kappa")
                .id_source(format!("kappa_{:?}", self.id()))
                .default_open(true)
                .show(ui, |ui| {
                    if self.kappa.configurable_ui(ui, ctx, scene_edits) {
                        update_parent = true;
                    }
                });
            update_parent
        }
    }
}

test_sample_equal_eval_over_pdf!(Conductor, ConductorConfig::default(), 1000);
test_sample_and_pdf_consistent!(Conductor, ConductorConfig::default(), 1000);
