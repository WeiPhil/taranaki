use super::BsdfInterface;

use crate::{
    base::records::{BsdfLobe, BsdfRecord, Measure},
    base::{
        bitmap::DataFormat,
        configparsing::{
            variants::{array2f_or_float, texture_or_reflectance_spectrum},
            Configurable, TnkiConfigId,
        },
        frame::Frame,
        microfacet::MicrofacetDistributionInterface,
        microfacet::{BeckmannDistribtion, GgxDistribution, MicrofacetDistribution},
        optics::{fresnel_complex_exact, reflect_around},
        spectrum::{rgb::RgbSpectrum, SpectralPdf, Spectrum, Zero},
        vector::*,
    },
    gen_struct_config,
    samplers::{Sampler, SamplerInterface},
    test_sample_and_pdf_consistent, test_sample_equal_eval_over_pdf,
    textures::{Texture, TextureConfig, TextureInterface},
};

use std::fmt::Debug;
#[derive(Debug, Clone)]
pub struct RoughConductor {
    /// Relative index of refraction eta = n_t / n_i
    eta: Texture,
    /// Extinction coefficient kappa = k_t / n_i
    kappa: Texture,
    /// Microfacet distribution model used
    micro_dist: MicrofacetDistribution,
    /// A unique id in sync with the associated configuration
    config_id: TnkiConfigId,
}

gen_struct_config!(RoughConductorConfig for RoughConductor, {
    distribution : String where "default_distribution" = String::from("ggx"),
    #[serde(deserialize_with = "array2f_or_float")]
    alpha: Vector2f where "default_alpha" = Vector2f::new(0.1,0.1),
    #[serde(deserialize_with = "texture_or_reflectance_spectrum")]
    eta: TextureConfig where "default_eta" = TextureConfig::from(RgbSpectrum::Reflectance{ rgb : Color3f::zeros()}),
    #[serde(deserialize_with = "texture_or_reflectance_spectrum")]
    kappa: TextureConfig where "default_kappa" = TextureConfig::from(RgbSpectrum::Reflectance{ rgb : Color3f::repeat(1.0)}),
});

impl RoughConductor {
    pub fn new(mut config: RoughConductorConfig) -> RoughConductor {
        let config_id = config.id();
        // We clamp the roughness to 1e-4 to avoid any issues
        let alpha = Vector2f::new(config.alpha.x.max(1e-4), config.alpha.y.max(1e-4));
        let micro_dist = match config.distribution.as_ref() {
            "ggx" => GgxDistribution::new(alpha.x, alpha.y).into(),
            "beckmann" => BeckmannDistribtion::new(alpha.x, alpha.y).into(),
            _ => {
                panic!("distribution: expects 'ggx' or 'beckmann'")
            }
        };

        // Set the data format to reflectance data for both kappa and eta if not specified
        if let TextureConfig::Bitmap(config) = &mut config.eta {
            if let DataFormat::Auto = config.format {
                config.format = DataFormat::ReflectanceRgb;
            }
        }
        if let TextureConfig::Bitmap(config) = &mut config.kappa {
            if let DataFormat::Auto = config.format {
                config.format = DataFormat::ReflectanceRgb;
            }
        }

        RoughConductor {
            micro_dist,
            eta: config.eta.into(),
            kappa: config.kappa.into(),
            config_id,
        }
    }
}

impl BsdfInterface for RoughConductor {
    fn sample(&self, bsdf_rec: &mut BsdfRecord, sampler: &mut Sampler) -> Spectrum {
        // If the incident direction is not in the right hemisphere
        if Frame::cos_theta(&bsdf_rec.wi) <= 0.0 {
            return Spectrum::zero();
        }

        bsdf_rec.eta = 1.0;

        // Sample the distribution of visible microfacet normal
        let m = self.micro_dist.sample(&bsdf_rec.wi, sampler.next_2d());

        // Avoids a rare case where the normal constructed had infinite slope
        if !m.x.is_finite() || !m.y.is_finite() {
            return Spectrum::zero();
        }

        // Reflected incident direction about m
        bsdf_rec.wo = Some(reflect_around(&bsdf_rec.wi, &m));
        bsdf_rec.sampled_lobe = BsdfLobe::GLOSSY_REFLECTION;

        // Check that we are on the correct side of the hemisphere
        if Frame::cos_theta(&bsdf_rec.wo.unwrap()) <= 0.0 {
            return Spectrum::zero();
        }

        let g_wo = self.micro_dist.smith_g1(&bsdf_rec.wo.unwrap(), &m);
        let f: Spectrum = fresnel_complex_exact(
            bsdf_rec.wi.dot(&m),
            &self.eta.eval(bsdf_rec.its),
            &self.kappa.eval(bsdf_rec.its),
        );

        // eval / pdf
        f * g_wo
    }

    fn eval(&self, bsdf_rec: &BsdfRecord) -> Spectrum {
        let wo = &bsdf_rec
            .wo
            .expect("Cannot evaluate the record for an unkown outgoing direction");

        // Check that we are on the correct side of the hemisphere
        if bsdf_rec.measure != Measure::SolidAngle
            || Frame::cos_theta(&bsdf_rec.wi) <= 0.0
            || Frame::cos_theta(wo) <= 0.0
        {
            return Spectrum::zero();
        }

        // Compute half-vector
        let wh = (bsdf_rec.wi + wo).normalize();

        let d = self.micro_dist.eval(&wh);

        if d == 0.0 {
            return Spectrum::zero();
        }
        let g = self.micro_dist.shadow_masking(&bsdf_rec.wi, wo, &wh);
        let f: Spectrum = fresnel_complex_exact(
            bsdf_rec.wi.dot(&wh),
            &self.eta.eval(bsdf_rec.its),
            &self.kappa.eval(bsdf_rec.its),
        );

        // The cos_theta(wo) factor in the denominator cancels out because
        // we evalute eval * cos_theta(wo)
        f * g * d / (4.0 * Frame::cos_theta(&bsdf_rec.wi))
    }

    fn pdf(&self, bsdf_rec: &BsdfRecord) -> SpectralPdf {
        let wo = &bsdf_rec
            .wo
            .expect("Cannot evaluate the record for an unkown outgoing direction");

        if bsdf_rec.measure != Measure::SolidAngle
            || Frame::cos_theta(&bsdf_rec.wi) <= 0.0
            || Frame::cos_theta(wo) <= 0.0
        {
            return SpectralPdf::zero();
        }
        let m = (bsdf_rec.wi + wo).normalize();

        let d = self.micro_dist.eval(&m);
        let g_wi = self.micro_dist.smith_g1(&bsdf_rec.wi, &m);

        if d == 0.0 {
            return SpectralPdf::zero();
        }

        // PDF_visible / jacobian , jacobian = wi.dot(&m).abs()
        SpectralPdf::from(d * g_wi / (4.0 * Frame::cos_theta(&bsdf_rec.wi)))
    }

    fn sample_and_pdf(
        &self,
        bsdf_rec: &mut BsdfRecord,
        sampler: &mut Sampler,
    ) -> (Spectrum, SpectralPdf) {
        // If the incident direction is not in the right hemisphere
        if Frame::cos_theta(&bsdf_rec.wi) <= 0.0 {
            return (Spectrum::zero(), SpectralPdf::zero());
        }

        bsdf_rec.eta = 1.0;

        // Sample the distribution of visible microfacet normal
        let m = self.micro_dist.sample(&bsdf_rec.wi, sampler.next_2d());

        // Avoids a rare case where the normal constructed had infinite slope
        if !m.x.is_finite() || !m.y.is_finite() {
            return (Spectrum::zero(), SpectralPdf::zero());
        }

        // Reflected incident direction about m
        let wo = 2.0 * (m.dot(&bsdf_rec.wi)) * m - bsdf_rec.wi;
        if Frame::cos_theta(&wo) <= 0.0 {
            return (Spectrum::zero(), SpectralPdf::zero());
        }

        bsdf_rec.wo = Some(wo);
        bsdf_rec.sampled_lobe = BsdfLobe::GLOSSY_REFLECTION;

        let g_wo = self.micro_dist.smith_g1(&bsdf_rec.wo.unwrap(), &m);
        let f: Spectrum = fresnel_complex_exact(
            bsdf_rec.wi.dot(&m),
            &self.eta.eval(bsdf_rec.its),
            &self.kappa.eval(bsdf_rec.its),
        );
        let d = self.micro_dist.eval(&m);

        if d == 0.0 {
            return (Spectrum::zero(), SpectralPdf::zero());
        }

        // PDF_visible / jacobian , jacobian = wi.dot(&m).abs()
        let g_wi = self.micro_dist.smith_g1(&bsdf_rec.wi, &m);
        let pdf = SpectralPdf::from(d * g_wi / (4.0 * Frame::cos_theta(&bsdf_rec.wi)));

        (f * g_wo, pdf)
    }

    fn lobes(&self) -> BsdfLobe {
        // TODO : add anysotropy based on roughness
        BsdfLobe::GLOSSY_REFLECTION | BsdfLobe::FRONT_SIDE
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
            configparsing::ui::{update_on_drag_or_lost_focus, ConfigurableUi},
            spectrum::rgb::RgbSpectrum,
        },
        scene::SceneEdit,
    };
    use std::collections::HashMap;

    impl ConfigurableUi for RoughConductorConfig {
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
                ui.horizontal(|ui| {
                    ui.label("distribution todo");
                });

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
            });
            update_parent
        }
    }
}

test_sample_equal_eval_over_pdf!(RoughConductor, RoughConductorConfig::default(), 1000, 1e-5);
test_sample_and_pdf_consistent!(RoughConductor, RoughConductorConfig::default(), 1000, 1e-3);
