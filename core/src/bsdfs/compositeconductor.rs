use super::{Bsdf, BsdfConfig, BsdfInterface, RoughConductorConfig};

use crate::{
    base::{
        configparsing::{Configurable, TnkiConfigId},
        microfacet::MicrofacetDistType,
        optics::gulbrandsen_mapping,
        records::{BsdfLobe, BsdfRecord, ItsRecord},
        spectrum::{SpectralPdf, Spectrum, SpectrumType},
        vector::{Color3f, Vector2f},
        Float,
    },
    gen_struct_config,
    samplers::{Sampler, SamplerInterface},
    test_sample_and_pdf_consistent, test_sample_equal_eval_over_pdf,
    textures::{constantspectrum::SpectrumDisplayMode, ConstantSpectrumConfig, TextureConfig},
};
use std::fmt::Debug;

/// The bumpmap bsdf does no
#[derive(Clone, Debug)]
pub struct CompositeConductor {
    /// The nested bsdf that will be evaluated when hitting the front
    narrow_bsdf: Box<Bsdf>,
    /// The nested bsdf that will be evaluated when hitting the back
    /// If none specified it will use the front one by default
    wide_bsdf: Box<Bsdf>,
    /// The mixture ratio between the narrow and wide bsdf
    beta: Float,
    /// A unique id in sync with the associated configuration
    config_id: TnkiConfigId,
}

gen_struct_config!(CompositeConductorConfig for CompositeConductor, {
    distribution : MicrofacetDistType = MicrofacetDistType::Ggx,
    r_c: Color3f = Color3f::repeat(0.5),
    g: Color3f = Color3f::repeat(0.5),
    alpha_n: Vector2f = Vector2f::repeat(0.05),
    beta_h: Float = 0.05,
    lamda_h : Vector2f = Vector2f::repeat(4.0),
});

impl From<CompositeConductorConfig> for CompositeConductor {
    /// Create a new double-sided texture from the given config
    fn from(config: CompositeConductorConfig) -> CompositeConductor {
        let config_id = config.id();

        let (narrow_bsdf, wide_bsdf, beta) =
            CompositeConductor::composite_brdf_from_haze_mapping(config);

        CompositeConductor {
            beta,
            narrow_bsdf: Box::new(narrow_bsdf.into()),
            wide_bsdf: Box::new(wide_bsdf.into()),
            config_id,
        }
    }
}

impl CompositeConductor {
    /// Maps artistic parameters to the narrow and wide physical BSDF as well as the mixture ration
    /// to form the composite BSDF
    pub fn composite_brdf_from_haze_mapping(
        config: CompositeConductorConfig,
    ) -> (BsdfConfig, BsdfConfig, Float) {
        let alpha_n = config.alpha_n;
        let alpha_w = alpha_n.component_mul(&(Vector2f::repeat(1.0) + config.lamda_h));

        let p = alpha_n.product() / alpha_w.product();
        let r_c_hat = config.r_c.max();

        let k_h = if r_c_hat <= p {
            config.beta_h * r_c_hat / p
        } else {
            config.beta_h * (1.0 - r_c_hat) / (1.0 - p)
        };

        let r_hat = r_c_hat + (1.0 - p) * k_h;

        let (eta, kappa) = gulbrandsen_mapping(r_hat / r_c_hat * config.r_c, config.g);

        let beta = k_h / r_hat;

        let (eta_tex, kappa_tex): (TextureConfig, TextureConfig) = (
            ConstantSpectrumConfig::new(eta, SpectrumType::Reflectance, SpectrumDisplayMode::Raw)
                .into(),
            ConstantSpectrumConfig::new(kappa, SpectrumType::Reflectance, SpectrumDisplayMode::Raw)
                .into(),
        );

        let narrow_bsdf = BsdfConfig::from(RoughConductorConfig::new(
            config.distribution,
            alpha_n,
            eta_tex.clone(),
            kappa_tex.clone(),
        ));
        let wide_bsdf = BsdfConfig::from(RoughConductorConfig::new(
            config.distribution,
            alpha_w,
            eta_tex,
            kappa_tex,
        ));

        (narrow_bsdf, wide_bsdf, beta)
    }
}

impl BsdfInterface for CompositeConductor {
    fn sample_and_pdf(
        &self,
        bsdf_rec: &mut BsdfRecord,
        sampler: &mut Sampler,
    ) -> (Spectrum, SpectralPdf) {
        if sampler.next() <= self.beta {
            // sample wide component
            let (sampled, pdf) = self.wide_bsdf.sample_and_pdf(bsdf_rec, sampler);
            (sampled, pdf * self.beta)
        } else {
            // sample narrow component
            let (sampled, pdf) = self.narrow_bsdf.sample_and_pdf(bsdf_rec, sampler);
            (sampled, pdf * (1.0 - self.beta))
        }
    }

    fn eval(&self, bsdf_rec: &BsdfRecord) -> Spectrum {
        (1.0 - self.beta) * self.narrow_bsdf.eval(bsdf_rec)
            + self.beta * self.wide_bsdf.eval(bsdf_rec)
    }

    fn pdf(&self, bsdf_rec: &BsdfRecord) -> SpectralPdf {
        (1.0 - self.beta) * self.narrow_bsdf.pdf(bsdf_rec)
            + self.beta * self.wide_bsdf.pdf(bsdf_rec)
    }

    fn lobes(&self, its: &ItsRecord) -> BsdfLobe {
        self.narrow_bsdf.lobes(its) | self.wide_bsdf.lobes(its)
    }

    fn config_id(&self) -> TnkiConfigId {
        self.config_id
    }
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;
    use crate::{
        base::configparsing::ui::{update_on_drag_or_lost_focus, ConfigurableUi, UpdateWith},
        scene::SceneEdit,
    };
    use std::collections::HashMap;

    impl UpdateWith<CompositeConductorConfig> for CompositeConductor {
        fn update_with(&mut self, config: CompositeConductorConfig) {
            if self.config_id != config.id() {
                debug!("Updating from a configurable with a distinct id!");
            }

            let (narrow_bsdf, wide_bsdf, beta) =
                CompositeConductor::composite_brdf_from_haze_mapping(config);

            self.beta = beta;
            self.narrow_bsdf = Box::new(narrow_bsdf.into());
            self.wide_bsdf = Box::new(wide_bsdf.into());
        }
    }

    impl ConfigurableUi for CompositeConductorConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label("r_c (core reflectivity)");

                    let mut rgb_f32 = self.r_c.cast::<f32>();
                    if ui
                        .color_edit_button_rgb(&mut rgb_f32.data.0[0])
                        .on_hover_text("reflectance")
                        .changed()
                    {
                        self.r_c = rgb_f32.cast::<Float>();
                        update_parent = true
                    }
                });

                ui.horizontal(|ui| {
                    ui.label("g (edge tint)");

                    let mut rgb_f32 = self.g.cast::<f32>();
                    if ui
                        .color_edit_button_rgb(&mut rgb_f32.data.0[0])
                        .on_hover_text("reflectance")
                        .changed()
                    {
                        self.g = rgb_f32.cast::<Float>();
                        update_parent = true
                    }
                });

                ui.horizontal(|ui| {
                    if self.distribution.configurable_ui(ui, ctx, scene_edits) {
                        update_parent = true;
                    }
                });

                ui.horizontal(|ui| {
                    ui.label("narrow roughness (alpha)");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.alpha_n[0])
                                .speed(0.005)
                                .clamp_range(0.0001..=10.0)
                                .prefix("x: "),
                        ),
                        &mut update_parent,
                    );

                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.alpha_n[1])
                                .speed(0.005)
                                .clamp_range(0.0001..=10.0)
                                .prefix("y: "),
                        ),
                        &mut update_parent,
                    );
                });

                ui.horizontal(|ui| {
                    ui.label("available haze effect (beta_h)");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.beta_h)
                                .speed(0.001)
                                .clamp_range(0.0..=0.9999)
                                .prefix("x: "),
                        ),
                        &mut update_parent,
                    );
                });

                ui.horizontal(|ui| {
                    ui.label("halo extent (lamda)");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.lamda_h[0])
                                .speed(0.001)
                                .clamp_range(0.0..=30.0)
                                .prefix("x: "),
                        ),
                        &mut update_parent,
                    );

                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.lamda_h[1])
                                .speed(0.001)
                                .clamp_range(0.0..=30.0)
                                .prefix("y: "),
                        ),
                        &mut update_parent,
                    );
                });

                ui.collapsing("Physical Parameters", |ui| {
                    let alpha_n = self.alpha_n;
                    let alpha_w = alpha_n.component_mul(&(Vector2f::repeat(1.0) + self.lamda_h));

                    let p = alpha_n.product() / alpha_w.product();
                    let r_c_hat = self.r_c.max();

                    let k_h = if r_c_hat <= p {
                        self.beta_h * r_c_hat / p
                    } else {
                        self.beta_h * (1.0 - r_c_hat) / (1.0 - p)
                    };

                    let r_hat = r_c_hat + (1.0 - p) * k_h;

                    let (eta, kappa) = gulbrandsen_mapping(r_hat / r_c_hat * self.r_c, self.g);

                    let beta = k_h / r_hat;

                    ui.label(format!("alpha_n : {:?}", alpha_n));
                    ui.label(format!("alpha_w : {:?}", alpha_w));
                    ui.label(format!("p : {:?}", p));
                    ui.label(format!("k_h (haze intensity): {:?}", k_h));
                    ui.label(format!("beta : {:?}", beta));
                    ui.label(format!("eta : {:?}", eta));
                    ui.label(format!("kappa : {:?}", kappa));
                })
            });
            update_parent
        }
    }
}

test_sample_equal_eval_over_pdf!(
    CompositeConductor,
    CompositeConductorConfig::default(),
    1000,
    1e-4
);
test_sample_and_pdf_consistent!(
    CompositeConductor,
    CompositeConductorConfig::default(),
    1000,
    1e-4
);
