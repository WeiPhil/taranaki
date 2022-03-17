use super::{Bsdf, BsdfConfig, BsdfInterface, RoughDielectricConfig};

use crate::{
    base::{
        configparsing::{Configurable, TnkiConfigId},
        microfacet::MicrofacetDistType,
        records::{BsdfLobe, BsdfRecord, ItsRecord},
        spectrum::{SpectralPdf, Spectrum},
        vector::Vector2f,
        Float,
    },
    gen_struct_config,
    samplers::{Sampler, SamplerInterface},
    test_sample_and_pdf_consistent, test_sample_equal_eval_over_pdf,
};
use std::fmt::Debug;

/// The bumpmap bsdf does no
#[derive(Clone, Debug)]
pub struct CompositeDielectric {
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

gen_struct_config!(CompositeDielectricConfig for CompositeDielectric, {
    distribution : MicrofacetDistType = MicrofacetDistType::Ggx,
    r_c: Float = 0.05,
    alpha_n: Vector2f = Vector2f::repeat(0.05),
    beta_h: Float = 0.05,
    lamda_h : Vector2f = Vector2f::repeat(4.0),
});

impl From<CompositeDielectricConfig> for CompositeDielectric {
    /// Create a new double-sided texture from the given config
    fn from(config: CompositeDielectricConfig) -> CompositeDielectric {
        let config_id = config.id();

        let (narrow_bsdf, wide_bsdf, beta) =
            CompositeDielectric::composite_brdf_from_haze_mapping(config);

        CompositeDielectric {
            beta,
            narrow_bsdf: Box::new(narrow_bsdf.into()),
            wide_bsdf: Box::new(wide_bsdf.into()),
            config_id,
        }
    }
}

impl CompositeDielectric {
    /// Maps artistic parameters to the narrow and wide physical BSDF as well as the mixture ration
    /// to form the composite BSDF
    pub fn composite_brdf_from_haze_mapping(
        config: CompositeDielectricConfig,
    ) -> (BsdfConfig, BsdfConfig, Float) {
        let alpha_n = config.alpha_n;
        let alpha_w = alpha_n.component_mul(&(Vector2f::repeat(1.0) + config.lamda_h));
        let p = alpha_n.product() / alpha_w.product();
        let k_h = if config.r_c <= p {
            config.beta_h * config.r_c / p
        } else {
            config.beta_h * (1.0 - config.r_c) / (1.0 - p)
        };
        let r = config.r_c + (1.0 - p) * k_h;

        let eta = (1.0 + r) / (1.0 - r);
        let beta = k_h / r;

        let narrow_bsdf = BsdfConfig::from(RoughDielectricConfig::new(
            alpha_n,
            1.0,
            eta,
            config.distribution,
        ));
        let wide_bsdf = BsdfConfig::from(RoughDielectricConfig::new(
            alpha_w,
            1.0,
            eta,
            config.distribution,
        ));

        (narrow_bsdf, wide_bsdf, beta)
    }
}

impl BsdfInterface for CompositeDielectric {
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

    impl UpdateWith<CompositeDielectricConfig> for CompositeDielectric {
        fn update_with(&mut self, config: CompositeDielectricConfig) {
            if self.config_id != config.id() {
                debug!("Updating from a configurable with a distinct id!");
            }

            let (narrow_bsdf, wide_bsdf, beta) =
                CompositeDielectric::composite_brdf_from_haze_mapping(config);

            self.beta = beta;
            self.narrow_bsdf = Box::new(narrow_bsdf.into());
            self.wide_bsdf = Box::new(wide_bsdf.into());
        }
    }

    impl ConfigurableUi for CompositeDielectricConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label("r_c");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.r_c)
                                .clamp_range(0.0..=1.0)
                                .speed(0.01),
                        ),
                        &mut update_parent,
                    );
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
                                .clamp_range(0.0..=1.0)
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
                    let k_h = if self.r_c <= p {
                        self.beta_h * self.r_c / p
                    } else {
                        self.beta_h * (1.0 - self.r_c) / (1.0 - p)
                    };
                    let r = self.r_c + (1.0 - p) * k_h;

                    let eta = (1.0 + r) / (1.0 - r);
                    let beta = k_h / r;

                    ui.label(format!("eta : {:?}", eta));
                    ui.label(format!("alpha_n : {:?}", alpha_n));
                    ui.label(format!("alpha_w : {:?}", alpha_w));
                    ui.label(format!("p : {:?}", p));
                    ui.label(format!("k_h : {:?}", k_h));
                    ui.label(format!("beta : {:?}", beta));
                })
            });
            update_parent
        }
    }
}

test_sample_equal_eval_over_pdf!(
    CompositeDielectric,
    CompositeDielectricConfig::default(),
    1000,
    1e-4
);
test_sample_and_pdf_consistent!(
    CompositeDielectric,
    CompositeDielectricConfig::default(),
    1000,
    1e-4
);
