use super::BsdfInterface;
use crate::{
    base::configparsing::variants::{array2f_or_float, texture_or_reflectance_spectrum},
    base::{
        bitmap::DataFormat,
        configparsing::Configurable,
        frame::Frame,
        microfacet::{
            BeckmannDistribtion, GgxDistribution, MicrofacetDistribution,
            MicrofacetDistributionInterface,
        },
        optics::{fresnel, reflect_around},
        spectrum::{rgb::RgbSpectrum, SpectralPdf, Spectrum, Zero},
        vector::*,
        warp, Float, INV_PI,
    },
    base::{
        configparsing::TnkiConfigId,
        records::{BsdfLobe, BsdfRecord, Measure},
    },
    gen_struct_config,
    samplers::{Sampler, SamplerInterface},
    test_sample_and_pdf_consistent, test_sample_equal_eval_over_pdf,
    textures::{Texture, TextureConfig, TextureInterface},
};
use std::fmt::Debug;

#[derive(Clone)]
pub struct RoughPlastic {
    /// The relative index of refraction
    eta: Float,
    /// Inverse of the relative index of refraction
    inv_eta: Float,
    /// Microfacet distribution
    micro_dist: MicrofacetDistribution,
    /// Albedo of the diffuse component
    albedo: Texture,
    /// Specular normalization factor for energy conservation
    ks: Float,
    /// A unique id in sync with the associated configuration
    config_id: TnkiConfigId,
}

gen_struct_config!(RoughPlasticConfig for RoughPlastic, {
    #[serde(deserialize_with = "array2f_or_float")]
    alpha: Vector2f where "default_alpha" = Vector2f::new(0.1,0.1),
    /// Interior medium index of refraction, default = air
    ext_ior : Float where "default_ext_ior" = 1.000277 ,
    /// Extorior medium index of refraction, default = BK7 borosilicate optical glass
    int_ior : Float where "default_int_ior" = 1.5046 ,
    /// Microfacet distribution model used
    distribution : String where "default_distribution" = String::from("ggx"),
    #[serde(deserialize_with = "texture_or_reflectance_spectrum")]
    albedo: TextureConfig where "default_albedo" = TextureConfig::from(RgbSpectrum::Reflectance{ rgb : Color3f::repeat(0.5)}),
});

impl RoughPlastic {
    pub fn new(mut config: RoughPlasticConfig) -> RoughPlastic {
        let config_id = config.id();
        let eta = config.int_ior / config.ext_ior;
        let alpha = config.alpha;

        let micro_dist: MicrofacetDistribution;
        micro_dist = match config.distribution.as_ref() {
            "ggx" => GgxDistribution::new(alpha.x, alpha.y).into(),
            "beckmann" => BeckmannDistribtion::new(alpha.x, alpha.y).into(),
            _ => {
                panic!("[RoughPlastic] expects \"ggx\" or \"beckmann\" as microfacet distribution!")
            }
        };

        if let TextureConfig::Bitmap(config) = &mut config.albedo {
            if let DataFormat::Auto = config.format {
                config.format = DataFormat::ReflectanceRgb;
            }
        }

        let albedo = Texture::from(config.albedo);
        let mean: Vector3f = albedo.mean_float3();

        RoughPlastic {
            eta,
            inv_eta: 1.0 / eta,
            micro_dist,
            albedo,
            ks: 1.0 - mean.max(),
            config_id,
        }
    }
}

// TODO : Add naive sampling strategies
impl BsdfInterface for RoughPlastic {
    fn sample(&self, bsdf_rec: &mut BsdfRecord, sampler: &mut Sampler) -> Spectrum {
        // If the incident direction is not in the right hemisphere
        if Frame::cos_theta(&bsdf_rec.wi) <= 0.0 {
            return Spectrum::zero();
        }

        // Relative index of refraction
        bsdf_rec.eta = 1.0;

        let mut sample = sampler.next_2d();

        let cos_theta_wo;
        if sample.x < self.ks {
            // specular case
            sample.x /= self.ks;

            // Sample the distribution of visible microfacet normal
            let m = self.micro_dist.sample(&bsdf_rec.wi, sample);

            // Avoids a rare case where the normal constructed had infinite slope
            if !m.x.is_finite() || !m.y.is_finite() {
                return Spectrum::zero();
            }

            // Reflected incident direction about m
            bsdf_rec.wo = Some(reflect_around(&bsdf_rec.wi, &m));
            bsdf_rec.sampled_lobe = BsdfLobe::GLOSSY_REFLECTION;

            cos_theta_wo = Frame::cos_theta(&bsdf_rec.wo.unwrap());
            if cos_theta_wo <= 0.0 {
                return Spectrum::zero();
            }
        } else {
            // diffuse case
            sample.x = (sample.x - self.ks) / (1.0 - self.ks);

            bsdf_rec.wo = Some(warp::square_to_cosine_hemisphere(sample));
            bsdf_rec.sampled_lobe = BsdfLobe::DIFFUSE_REFLECTION;
        }

        let pdf = self.pdf(bsdf_rec);

        if pdf.is_zero() {
            Spectrum::zero()
        } else {
            self.eval(bsdf_rec) / pdf
        }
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

        // Only diffuse component
        if d == 0.0 {
            return self.albedo.eval(bsdf_rec.its) * INV_PI * Frame::cos_theta(wo);
        }
        let g = self.micro_dist.shadow_masking(&bsdf_rec.wi, wo, &wh);
        let (_, f) = fresnel(bsdf_rec.wi.dot(&wh), self.eta, self.inv_eta);

        // Note that the cos_theta(wo) factor cancels out for the microfacet component
        self.albedo.eval(bsdf_rec.its) * INV_PI * Frame::cos_theta(wo)
            + Spectrum::from(self.ks * (f * g * d) / (4.0 * Frame::cos_theta(&bsdf_rec.wi)))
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
        let g1 = self.micro_dist.smith_g1(&bsdf_rec.wi, &m);

        // Only diffuse component
        if d == 0.0 {
            return SpectralPdf::from((1.0 - self.ks) * warp::square_to_cosine_hemisphere_pdf(wo));
        }

        SpectralPdf::from(
            self.ks * d * g1 / (4.0 * Frame::cos_theta(&bsdf_rec.wi))
                + (1.0 - self.ks) * warp::square_to_cosine_hemisphere_pdf(wo),
        )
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

        // Relative index of refraction
        bsdf_rec.eta = 1.0;

        let mut sample = sampler.next_2d();

        let cos_theta_wo;
        if sample.x < self.ks {
            // specular case
            sample.x /= self.ks;

            // Sample the distribution of visible microfacet normal
            let m = self.micro_dist.sample(&bsdf_rec.wi, sample);

            // Avoids a rare case where the normal constructed had infinite slope
            if !m.x.is_finite() || !m.y.is_finite() {
                return (Spectrum::zero(), SpectralPdf::zero());
            }

            // Reflected incident direction about m
            bsdf_rec.wo = Some(reflect_around(&bsdf_rec.wi, &m));
            bsdf_rec.sampled_lobe = BsdfLobe::GLOSSY_REFLECTION;

            cos_theta_wo = Frame::cos_theta(&bsdf_rec.wo.unwrap());
            if cos_theta_wo <= 0.0 {
                return (Spectrum::zero(), SpectralPdf::zero());
            }
        } else {
            // diffuse case
            sample.x = (sample.x - self.ks) / (1.0 - self.ks);

            bsdf_rec.wo = Some(warp::square_to_cosine_hemisphere(sample));
            bsdf_rec.sampled_lobe = BsdfLobe::DIFFUSE_REFLECTION;
        }

        let pdf = self.pdf(bsdf_rec);

        if pdf.is_zero() {
            (Spectrum::zero(), SpectralPdf::zero())
        } else {
            (self.eval(bsdf_rec) / pdf, pdf)
        }
    }

    fn lobes(&self) -> BsdfLobe {
        // TODO : add anysotropy based on roughness
        BsdfLobe::GLOSSY_REFLECTION | BsdfLobe::FRONT_SIDE
    }

    fn config_id(&self) -> TnkiConfigId {
        self.config_id
    }
}

impl Debug for RoughPlastic {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        fmt.debug_struct("RoughPlastic")
            .field("albedo", &self.albedo)
            .field("ks", &self.ks)
            .field("eta", &self.eta)
            .field("micro_dist", &self.micro_dist)
            .field("config_id", &self.config_id)
            .finish()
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

    impl ConfigurableUi for RoughPlasticConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::CtxRef,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label("albedo");
                    match &mut self.albedo {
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
                    ui.label("external IOR");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.ext_ior)
                                .clamp_range(1.0..=Float::MAX)
                                .speed(0.001),
                        ),
                        &mut update_parent,
                    );
                });

                ui.horizontal(|ui| {
                    ui.label("interior IOR");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.int_ior)
                                .clamp_range(1.0..=Float::MAX)
                                .speed(0.001),
                        ),
                        &mut update_parent,
                    );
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

test_sample_equal_eval_over_pdf!(RoughPlastic, RoughPlasticConfig::default(), 1000, 1e-5);
test_sample_and_pdf_consistent!(RoughPlastic, RoughPlasticConfig::default(), 1000);
