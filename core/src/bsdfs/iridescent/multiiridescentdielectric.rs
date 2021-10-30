use crate::{
    base::records::{BsdfLobe, BsdfRecord},
    base::{
        configparsing::{Configurable, TnkiConfigId},
        frame::Frame,
        optics::{multilayered_thin_film_reflectance, reflect, refract},
        records::Measure,
        spectrum::{SpectralPdf, Spectrum, Zero},
    },
    bsdfs::{
        iridescent::{ThinFilmLayer, ThinFilmLayerConfig},
        BsdfInterface,
    },
    gen_struct_config,
    samplers::{Sampler, SamplerInterface},
    test_sample_and_pdf_consistent, test_sample_equal_eval_over_pdf,
};

#[cfg(feature = "rgb")]
use crate::base::spectrum::SampledWavelengths;

use std::fmt::Debug;
#[derive(Debug, Clone)]
pub struct MultiIridescentDielectric {
    /// Layers
    layers: Vec<ThinFilmLayer>,
    /// A unique id in sync with the associated configuration
    config_id: TnkiConfigId,
}

gen_struct_config!(MultiIridescentDielectricConfig for MultiIridescentDielectric, {
    layers: Vec<ThinFilmLayerConfig> where "default_layers" = vec![ThinFilmLayerConfig::default(),ThinFilmLayerConfig::new(1.5046,400.0),ThinFilmLayerConfig::default()],
});

impl MultiIridescentDielectric {
    pub fn new(config: MultiIridescentDielectricConfig) -> MultiIridescentDielectric {
        let config_id = config.id();

        if cfg!(not(feature = "spectral")) {
            warn!("Iridescent materials are subject to spectral aliasing and should only be used in spectral mode.");
        }

        MultiIridescentDielectric {
            layers: config
                .layers
                .into_iter()
                .map(|layer_config| layer_config.into())
                .collect(),
            config_id,
        }
    }
}

impl BsdfInterface for MultiIridescentDielectric {
    fn sample(&self, bsdf_rec: &mut BsdfRecord, sampler: &mut Sampler) -> Spectrum {
        let cos_theta_i = Frame::cos_theta(&bsdf_rec.its.wi);

        let sampled_wavelengths = {
            // For RGB we take the wavelength corresponding to the mode of each CIE XYZ sensitivity curve
            #[cfg(feature = "rgb")]
            {
                &SampledWavelengths::from_slice(&[580.0, 550.0, 450.0])
            }
            // Otherwise we use the incoming wavelength at the intersection
            #[cfg(feature = "spectral")]
            {
                &bsdf_rec.its.wavelengths
            }
        };

        let (reflectance, cos_theta_t) =
            multilayered_thin_film_reflectance(&self.layers, cos_theta_i, sampled_wavelengths);

        if sampler.next() <= reflectance.mean() {
            // sampling a reflection
            bsdf_rec.wo = Some(reflect(&bsdf_rec.wi));
            bsdf_rec.sampled_lobe = BsdfLobe::DIRAC_REFLECTION;
            bsdf_rec.eta = 1.0;
            bsdf_rec.measure = Measure::Dirac;
            Spectrum::from(reflectance / reflectance.mean())
        } else {
            let num_layers = self.layers.len();
            // sampling a refraction
            bsdf_rec.wo = Some(refract(
                &bsdf_rec.wi,
                cos_theta_t,
                self.layers[num_layers - 1].eta / self.layers[0].eta,
                self.layers[0].eta / self.layers[num_layers - 1].eta,
            ));
            bsdf_rec.sampled_lobe = BsdfLobe::DIRAC_TRANSMISSION;
            bsdf_rec.measure = Measure::Dirac;

            /*
             *  When a transmission occurs we need to rescale the radiance to take into
             *  account the solid angle compression. This usually cancels out along a path
             *  but can lead to small errors in certain setups.
             */
            let compression;
            if cos_theta_t < 0.0 {
                bsdf_rec.eta = self.layers[num_layers - 1].eta / self.layers[0].eta;
                compression = self.layers[0].eta / self.layers[num_layers - 1].eta;
            } else {
                bsdf_rec.eta = self.layers[0].eta / self.layers[num_layers - 1].eta;
                compression = self.layers[num_layers - 1].eta / self.layers[0].eta;
            };

            compression * compression * (Spectrum::from(1.0) - reflectance)
                / (1.0 - reflectance.mean())
        }
    }

    fn eval(&self, bsdf_rec: &BsdfRecord) -> Spectrum {
        let wo = &bsdf_rec
            .wo
            .expect("Cannot evaluate the record for an unkown outgoing direction");

        // The evaluation can only be non-zero if we explicitely requested for the discrete measure
        if bsdf_rec.measure != Measure::Dirac {
            return Spectrum::zero();
        }
        // Compute the fresnel
        let cos_theta_i = Frame::cos_theta(&bsdf_rec.its.wi);

        let sampled_wavelengths = {
            // For RGB we take the wavelength corresponding to the mode of each CIE XYZ sensitivity curve
            #[cfg(feature = "rgb")]
            {
                &SampledWavelengths::from_slice(&[580.0, 550.0, 450.0])
            }
            // Otherwise we use the incoming wavelength at the intersection
            #[cfg(feature = "spectral")]
            {
                &bsdf_rec.its.wavelengths
            }
        };

        let (reflectance, cos_theta_t) =
            multilayered_thin_film_reflectance(&self.layers, cos_theta_i, sampled_wavelengths);

        // We evaluate the reflection/refraction based on which hemisphere both directions are
        if Frame::cos_theta(&bsdf_rec.wi) * Frame::cos_theta(wo) >= 0.0 {
            if (reflect(&bsdf_rec.wi).dot(wo) - 1.0).abs() > 1e-3 {
                return Spectrum::zero();
            }
            Spectrum::from(reflectance)
        } else {
            let num_layers = self.layers.len();

            let refracted = refract(
                &bsdf_rec.wi,
                cos_theta_t,
                self.layers[num_layers - 1].eta / self.layers[0].eta,
                self.layers[0].eta / self.layers[num_layers - 1].eta,
            );

            if (refracted.dot(wo) - 1.0).abs() > 1e-3 {
                return Spectrum::zero();
            }
            /*
             *  When a transmission occurs we need to rescale the radiance to take into
             *  account the solid angle compression. This usually cancels out along a path
             *  but can lead to small errors in certain setups.
             *  TODO: only apply the compression for radiance, i.e. not for importance when light tracing
             */
            let compression;
            if cos_theta_t < 0.0 {
                compression = self.layers[0].eta / self.layers[num_layers - 1].eta;
            } else {
                compression = self.layers[num_layers - 1].eta / self.layers[0].eta;
            };

            (Spectrum::from(1.0) - reflectance) * compression * compression
        }
    }

    fn pdf(&self, bsdf_rec: &BsdfRecord) -> SpectralPdf {
        let wo = &bsdf_rec
            .wo
            .expect("Cannot evaluate the record for an unkown outgoing direction");

        // The pdf can only be non-zero if we explicitely requested for the discrete measure
        if bsdf_rec.measure != Measure::Dirac {
            return SpectralPdf::zero();
        }
        // Compute the fresnel
        let cos_theta_i = Frame::cos_theta(&bsdf_rec.its.wi);

        let sampled_wavelengths = {
            // For RGB we take the wavelength corresponding to the mode of each CIE XYZ sensitivity curve
            #[cfg(feature = "rgb")]
            {
                &SampledWavelengths::from_slice(&[580.0, 550.0, 450.0])
            }
            // Otherwise we use the incoming wavelength at the intersection
            #[cfg(feature = "spectral")]
            {
                &bsdf_rec.its.wavelengths
            }
        };

        let (reflectance, cos_theta_t) =
            multilayered_thin_film_reflectance(&self.layers, cos_theta_i, sampled_wavelengths);

        // We evaluate the reflection/refraction based on which hemisphere both directions are
        if Frame::cos_theta(&bsdf_rec.wi) * Frame::cos_theta(wo) >= 0.0 {
            if (reflect(&bsdf_rec.wi).dot(wo) - 1.0).abs() > 1e-3 {
                return SpectralPdf::zero();
            }
            SpectralPdf::from(reflectance.mean())
        } else {
            let num_layers = self.layers.len();

            let refracted = refract(
                &bsdf_rec.wi,
                cos_theta_t,
                self.layers[num_layers - 1].eta / self.layers[0].eta,
                self.layers[0].eta / self.layers[num_layers - 1].eta,
            );
            if (refracted.dot(wo) - 1.0).abs() > 1e-3 {
                return SpectralPdf::zero();
            }
            SpectralPdf::from(1.0 - reflectance.mean())
        }
    }

    fn sample_and_pdf(
        &self,
        bsdf_rec: &mut BsdfRecord,
        sampler: &mut Sampler,
    ) -> (Spectrum, SpectralPdf) {
        let cos_theta_i = Frame::cos_theta(&bsdf_rec.its.wi);

        let sampled_wavelengths = {
            // For RGB we take the wavelength corresponding to the mode of each CIE XYZ sensitivity curve
            #[cfg(feature = "rgb")]
            {
                &SampledWavelengths::from_slice(&[580.0, 550.0, 450.0])
            }
            // Otherwise we use the incoming wavelength at the intersection
            #[cfg(feature = "spectral")]
            {
                &bsdf_rec.its.wavelengths
            }
        };

        let (reflectance, cos_theta_t) =
            multilayered_thin_film_reflectance(&self.layers, cos_theta_i, sampled_wavelengths);

        if sampler.next() <= reflectance.mean() {
            // sampling a reflection
            bsdf_rec.wo = Some(reflect(&bsdf_rec.wi));
            bsdf_rec.sampled_lobe = BsdfLobe::DIRAC_REFLECTION;
            bsdf_rec.eta = 1.0;
            bsdf_rec.measure = Measure::Dirac;
            (
                Spectrum::from(reflectance / reflectance.mean()),
                SpectralPdf::from(reflectance.mean()),
            )
        } else {
            let num_layers = self.layers.len();
            // sampling a refraction
            bsdf_rec.wo = Some(refract(
                &bsdf_rec.wi,
                cos_theta_t,
                self.layers[num_layers - 1].eta / self.layers[0].eta,
                self.layers[0].eta / self.layers[num_layers - 1].eta,
            ));
            bsdf_rec.sampled_lobe = BsdfLobe::DIRAC_TRANSMISSION;
            bsdf_rec.measure = Measure::Dirac;

            /*
             *  When a transmission occurs we need to rescale the radiance to take into
             *  account the solid angle compression. This usually cancels out along a path
             *  but can lead to small errors in certain setups.
             */
            let compression;
            if cos_theta_t < 0.0 {
                bsdf_rec.eta = self.layers[num_layers - 1].eta / self.layers[0].eta;
                compression = self.layers[0].eta / self.layers[num_layers - 1].eta;
            } else {
                bsdf_rec.eta = self.layers[0].eta / self.layers[num_layers - 1].eta;
                compression = self.layers[num_layers - 1].eta / self.layers[0].eta;
            };

            (
                compression * compression * (Spectrum::from(1.0) - reflectance)
                    / (1.0 - reflectance.mean()),
                SpectralPdf::from(1.0 - reflectance.mean()),
            )
        }
    }

    fn lobes(&self) -> BsdfLobe {
        BsdfLobe::DIRAC | BsdfLobe::FRONT_SIDE | BsdfLobe::BACK_SIDE
    }

    fn config_id(&self) -> TnkiConfigId {
        self.config_id
    }
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;
    use crate::{base::configparsing::ui::ConfigurableUi, scene::SceneEdit};
    use std::collections::HashMap;

    impl ConfigurableUi for MultiIridescentDielectricConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.group(|ui| {
                ui.colored_label(egui::Color32::from_rgb(100, 150, 250), "\tlayers");
                ui.add_space(-4.0);
                ui.separator();

                let mut remove_layer_idx = usize::MAX;

                for (idx, layer_config) in self.layers.iter_mut().enumerate() {
                    ui.horizontal(|ui| {
                        if ui
                            .add(
                                egui::Button::new("🗑")
                                    .text_color(egui::Color32::from_rgb(200, 100, 100)),
                            )
                            .on_hover_text("Remove the thin layer")
                            .clicked()
                        {
                            update_parent = true;
                            remove_layer_idx = idx;
                        }
                        if layer_config.configurable_ui(ui, ctx, scene_edits) {
                            update_parent = true;
                        }
                    });

                    ui.separator();
                }

                if remove_layer_idx != usize::MAX {
                    self.layers.remove(remove_layer_idx);
                }

                if ui
                    .button("➕ Layer")
                    .on_hover_text("Add a thin layer")
                    .clicked()
                {
                    self.layers.push(ThinFilmLayerConfig::default());
                    update_parent = true;
                }
            });

            update_parent
        }
    }
}

test_sample_equal_eval_over_pdf!(
    MultiIridescentDielectric,
    MultiIridescentDielectricConfig::default(),
    1000
);
test_sample_and_pdf_consistent!(
    MultiIridescentDielectric,
    MultiIridescentDielectricConfig::default(),
    1000
);
