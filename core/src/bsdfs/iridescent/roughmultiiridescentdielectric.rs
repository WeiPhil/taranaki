use crate::{
    base::records::{BsdfLobe, BsdfRecord, Measure},
    base::{
        configparsing::{variants::array2f_or_float, Configurable, TnkiConfigId},
        frame::Frame,
        microfacet::*,
        optics::{multilayered_thin_film_reflectance, reflect_around, refract_around},
        spectrum::{SpectralPdf, Spectrum, Zero},
        vector::Vector2f,
    },
    bsdfs::{BsdfInterface, ThinFilmLayer, ThinFilmLayerConfig},
    gen_struct_config,
    samplers::{Sampler, SamplerInterface},
    test_sample_and_pdf_consistent, test_sample_equal_eval_over_pdf,
};

#[cfg(feature = "rgb")]
use crate::base::spectrum::SampledWavelengths;

use std::fmt::Debug;
#[derive(Debug, Clone)]
pub struct RoughMultiIridescentDielectric {
    /// Layers with different thickness and iors
    layers: Vec<ThinFilmLayer>,
    /// Microfacet distribution model used
    micro_dist: MicrofacetDistribution,
    /// A unique id in sync with the associated configuration
    config_id: TnkiConfigId,
}

gen_struct_config!(RoughMultiIridescentDielectricConfig for RoughMultiIridescentDielectric, {
    distribution : String where "default_distribution" = String::from("ggx"),
    #[serde(deserialize_with = "array2f_or_float")]
    alpha: Vector2f where "default_alpha" = Vector2f::new(0.1,0.1),
    layers: Vec<ThinFilmLayerConfig> where "default_layers" = vec![ThinFilmLayerConfig::default(),ThinFilmLayerConfig::new(1.5046,400.0),ThinFilmLayerConfig::default()],
});

impl RoughMultiIridescentDielectric {
    pub fn new(config: RoughMultiIridescentDielectricConfig) -> RoughMultiIridescentDielectric {
        let config_id = config.id();

        if cfg!(not(feature = "spectral")) {
            warn!("Iridescent materials are subject to spectral aliasing and should only be used in spectral mode.");
        }

        // We clamp the roughness to 1e-4 to avoid floating point issues
        let alpha = Vector2f::new(config.alpha.x.max(1e-4), config.alpha.y.max(1e-4));
        let micro_dist = match config.distribution.as_ref() {
            "ggx" => GgxDistribution::new(alpha.x, alpha.y).into(),
            "beckmann" => BeckmannDistribtion::new(alpha.x, alpha.y).into(),
            _ => {
                panic!("distribution: expects 'ggx' or 'beckmann'")
            }
        };

        RoughMultiIridescentDielectric {
            layers: config
                .layers
                .into_iter()
                .map(|layer_config| layer_config.into())
                .collect(),
            micro_dist,
            config_id,
        }
    }
}

impl BsdfInterface for RoughMultiIridescentDielectric {
    fn sample(&self, bsdf_rec: &mut BsdfRecord, sampler: &mut Sampler) -> Spectrum {
        // Sample the distribution of visible microfacet normal
        let m = self.micro_dist.sample(
            &(Frame::cos_theta(&bsdf_rec.wi).signum() * bsdf_rec.wi),
            sampler.next_2d(),
        );

        // Avoids a rare case where the normal constructed had infinite slope
        if !m.x.is_finite() || !m.y.is_finite() {
            return Spectrum::zero();
        }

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

        let (reflectance, cos_theta_t) = multilayered_thin_film_reflectance(
            &self.layers,
            bsdf_rec.wi.dot(&m),
            sampled_wavelengths,
        );

        let micro_facet_pdf = self
            .micro_dist
            .pdf(&(Frame::cos_theta(&bsdf_rec.wi).signum() * bsdf_rec.wi), &m);

        if micro_facet_pdf == 0.0 {
            return Spectrum::zero();
        }

        let (wo, weight) = if sampler.next() <= reflectance.mean() {
            // Reflected incident direction about m
            let wo = reflect_around(&bsdf_rec.wi, &m);

            bsdf_rec.eta = 1.0;
            bsdf_rec.wo = Some(wo);
            bsdf_rec.sampled_lobe = BsdfLobe::GLOSSY_REFLECTION;

            if Frame::cos_theta(&wo) * Frame::cos_theta(&bsdf_rec.wi) <= 0.0 {
                return Spectrum::zero();
            }

            (wo, reflectance / reflectance.mean())
        } else {
            let num_layers = self.layers.len();
            let eta = self.layers[num_layers - 1].eta / self.layers[0].eta;
            let inv_eta = self.layers[0].eta / self.layers[num_layers - 1].eta;

            // Refracted direction with respect to the halfvector m
            let wo = refract_around(&bsdf_rec.wi, &m, cos_theta_t, eta, inv_eta);

            bsdf_rec.wo = Some(wo);
            bsdf_rec.sampled_lobe = BsdfLobe::GLOSSY_TRANSMISSION;

            /*
             *  When a transmission occurs we need to rescale the radiance to take into
             *  account the solid angle compression. This usually cancels out along a path
             *  but can lead to small errors in certain setups.
             *  TODO: only apply the compression for radiance, i.e. not for importance when light tracing
             */
            let compression;
            if cos_theta_t < 0.0 {
                bsdf_rec.eta = eta;
                compression = inv_eta;
            } else {
                bsdf_rec.eta = inv_eta;
                compression = eta;
            };

            if Frame::cos_theta(&wo) * Frame::cos_theta(&bsdf_rec.wi) >= 0.0 {
                return Spectrum::zero();
            }

            (
                wo,
                compression * compression * (Spectrum::from(1.0) - reflectance)
                    / (1.0 - reflectance.mean()),
            )
        };

        // We use visible normal sampling
        let g1 = self.micro_dist.smith_g1(&wo, &m);

        weight * g1
    }

    fn eval(&self, bsdf_rec: &BsdfRecord) -> Spectrum {
        let wo = &bsdf_rec
            .wo
            .expect("Cannot evaluate the record for an unkown outgoing direction");

        if bsdf_rec.measure != Measure::SolidAngle {
            return Spectrum::zero();
        }

        let reflected = Frame::cos_theta(&bsdf_rec.wi) * Frame::cos_theta(wo) > 0.0;

        let num_layers = self.layers.len();
        let eta = self.layers[num_layers - 1].eta / self.layers[0].eta;
        let inv_eta = self.layers[0].eta / self.layers[num_layers - 1].eta;

        // We evaluate the reflection/refraction based on which hemisphere both directions are
        let mut wh = if reflected {
            (bsdf_rec.wi + wo).normalize()
        } else {
            if Frame::cos_theta(&bsdf_rec.wi) > 0.0 {
                (bsdf_rec.wi + eta * wo).normalize()
            } else {
                (bsdf_rec.wi + inv_eta * wo).normalize()
            }
        };

        wh *= Frame::cos_theta(&wh).signum();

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

        let (reflectance, _) = multilayered_thin_film_reflectance(
            &self.layers,
            wh.dot(&bsdf_rec.wi),
            sampled_wavelengths,
        );

        let d = self.micro_dist.eval(&wh);

        if d == 0.0 {
            return Spectrum::zero();
        }
        let g = self.micro_dist.shadow_masking(&bsdf_rec.wi, wo, &wh);

        if reflected {
            // The cos_theta(wo) factor in the denominator cancels out because
            // we evalute eval * cos_theta(wo)
            reflectance * g * d / (4.0 * Frame::cos_theta(&bsdf_rec.wi).abs())
        } else {
            // let compression;
            let eta = if Frame::cos_theta(&bsdf_rec.wi) > 0.0 {
                // compression = self.eta_ext / self.eta_base;
                eta
            } else {
                // compression = self.eta_base / self.eta_ext;
                inv_eta
            };

            let denom = bsdf_rec.wi.dot(&wh) + eta * wo.dot(&wh);

            // TODO: add eta factors and compression when not tracing importance

            (((Spectrum::from(1.0) - reflectance) * g * d * bsdf_rec.wi.dot(&wh) * wo.dot(&wh))
                / (Frame::cos_theta(&bsdf_rec.wi) * denom * denom))
                .abs()
        }
    }

    fn pdf(&self, bsdf_rec: &BsdfRecord) -> SpectralPdf {
        let wo = &bsdf_rec
            .wo
            .expect("Cannot evaluate the record for an unkown outgoing direction");

        if bsdf_rec.measure != Measure::SolidAngle {
            return SpectralPdf::zero();
        }

        let reflected = Frame::cos_theta(&bsdf_rec.wi) * Frame::cos_theta(wo) > 0.0;

        let num_layers = self.layers.len();
        let eta = self.layers[num_layers - 1].eta / self.layers[0].eta;
        let inv_eta = self.layers[0].eta / self.layers[num_layers - 1].eta;

        // We evaluate the reflection/refraction based on which hemisphere both directions are
        let mut wh = if reflected {
            (bsdf_rec.wi + wo).normalize()
        } else {
            if Frame::cos_theta(&bsdf_rec.wi) > 0.0 {
                (bsdf_rec.wi + eta * wo).normalize()
            } else {
                (bsdf_rec.wi + inv_eta * wo).normalize()
            }
        };

        let jacobian = if reflected {
            1.0 / (4.0 * wo.dot(&wh))
        } else {
            let eta = if Frame::cos_theta(&bsdf_rec.wi) > 0.0 {
                eta
            } else {
                inv_eta
            };
            let denom = bsdf_rec.wi.dot(&wh) + eta * wo.dot(&wh);

            (eta * eta * wo.dot(&wh)) / (denom * denom)
        };

        // Flip to be on macrosurface side
        wh *= Frame::cos_theta(&wh).signum();

        let micro_facet_pdf = self.micro_dist.pdf(
            &(Frame::cos_theta(&bsdf_rec.wi).signum() * bsdf_rec.wi),
            &wh,
        );

        if micro_facet_pdf == 0.0 {
            return SpectralPdf::zero();
        }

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

        let (reflectance, _) = multilayered_thin_film_reflectance(
            &self.layers,
            bsdf_rec.wi.dot(&wh),
            sampled_wavelengths,
        );

        if reflected {
            SpectralPdf::from((reflectance.mean() * micro_facet_pdf * jacobian).abs())
        } else {
            SpectralPdf::from(((1.0 - reflectance.mean()) * micro_facet_pdf * jacobian).abs())
        }
    }

    fn sample_and_pdf(
        &self,
        bsdf_rec: &mut BsdfRecord,
        sampler: &mut Sampler,
    ) -> (Spectrum, SpectralPdf) {
        // Sample the distribution of visible microfacet normal
        let m = self.micro_dist.sample(
            &(Frame::cos_theta(&bsdf_rec.wi).signum() * bsdf_rec.wi),
            sampler.next_2d(),
        );

        // Avoids a rare case where the normal constructed had infinite slope
        if !m.x.is_finite() || !m.y.is_finite() {
            return (Spectrum::zero(), SpectralPdf::zero());
        }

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

        let (reflectance, cos_theta_t) = multilayered_thin_film_reflectance(
            &self.layers,
            bsdf_rec.wi.dot(&m),
            sampled_wavelengths,
        );

        let micro_facet_pdf = self
            .micro_dist
            .pdf(&(Frame::cos_theta(&bsdf_rec.wi).signum() * bsdf_rec.wi), &m);

        if micro_facet_pdf == 0.0 {
            return (Spectrum::zero(), SpectralPdf::zero());
        }

        let (wo, weight, jacobian_reflectance) = if sampler.next() <= reflectance.mean() {
            // Reflected incident direction about m
            let wo = reflect_around(&bsdf_rec.wi, &m);

            bsdf_rec.eta = 1.0;
            bsdf_rec.wo = Some(wo);
            bsdf_rec.sampled_lobe = BsdfLobe::GLOSSY_REFLECTION;

            if Frame::cos_theta(&wo) * Frame::cos_theta(&bsdf_rec.wi) <= 0.0 {
                return (Spectrum::zero(), SpectralPdf::zero());
            }

            let jacobian = 1.0 / (4.0 * wo.dot(&m));

            (
                wo,
                reflectance / reflectance.mean(),
                jacobian * reflectance.mean(),
            )
        } else {
            let num_layers = self.layers.len();
            let eta = self.layers[num_layers - 1].eta / self.layers[0].eta;
            let inv_eta = self.layers[0].eta / self.layers[num_layers - 1].eta;

            // Refracted direction with respect to the halfvector m
            let wo = refract_around(&bsdf_rec.wi, &m, cos_theta_t, eta, inv_eta);

            bsdf_rec.wo = Some(wo);
            bsdf_rec.sampled_lobe = BsdfLobe::GLOSSY_TRANSMISSION;

            /*
             *  When a transmission occurs we need to rescale the radiance to take into
             *  account the solid angle compression. This usually cancels out along a path
             *  but can lead to small errors in certain setups.
             *  TODO: only apply the compression for radiance, i.e. not for importance when light tracing
             */
            let compression;
            if cos_theta_t < 0.0 {
                bsdf_rec.eta = eta;
                compression = inv_eta;
            } else {
                bsdf_rec.eta = inv_eta;
                compression = eta;
            };

            if Frame::cos_theta(&wo) * Frame::cos_theta(&bsdf_rec.wi) >= 0.0 {
                return (Spectrum::zero(), SpectralPdf::zero());
            }

            let denom = bsdf_rec.wi.dot(&m) + bsdf_rec.eta * wo.dot(&m);

            let jacobian = if denom.abs() < 1e-5 {
                1.0
            } else {
                bsdf_rec.eta * bsdf_rec.eta * wo.dot(&m) / (denom * denom)
            };

            (
                wo,
                compression * compression * (Spectrum::from(1.0) - reflectance)
                    / (1.0 - reflectance.mean()),
                jacobian * (1.0 - reflectance.mean()),
            )
        };

        // We use visible normal sampling
        let g1 = self.micro_dist.smith_g1(&wo, &m);

        (
            weight * g1,
            SpectralPdf::from((micro_facet_pdf * jacobian_reflectance).abs()),
        )
    }

    fn lobes(&self) -> BsdfLobe {
        // TODO : add anisotropy based on roughness
        BsdfLobe::GLOSSY_REFLECTION
            | BsdfLobe::GLOSSY_TRANSMISSION
            | BsdfLobe::FRONT_SIDE
            | BsdfLobe::BACK_SIDE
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

    impl ConfigurableUi for RoughMultiIridescentDielectricConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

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
    RoughMultiIridescentDielectric,
    RoughMultiIridescentDielectricConfig::new(
        "ggx".into(),
        Vector2f::new(0.1, 0.1),
        vec![
            ThinFilmLayerConfig::new(1.0, 400.0),
            ThinFilmLayerConfig::new(1.5, 400.0),
            ThinFilmLayerConfig::new(1.3, 400.0),
        ]
    ),
    1000,
    1e-5
);
test_sample_and_pdf_consistent!(
    RoughMultiIridescentDielectric,
    RoughMultiIridescentDielectricConfig::new(
        "ggx".into(),
        Vector2f::new(0.1, 0.1),
        vec![
            ThinFilmLayerConfig::new(1.0, 400.0),
            ThinFilmLayerConfig::new(1.5, 400.0),
            ThinFilmLayerConfig::new(1.3, 400.0),
        ]
    ),
    100,
    1e-3
);
