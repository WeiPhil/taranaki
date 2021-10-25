use super::BsdfInterface;

use crate::base::configparsing::{Configurable, TnkiConfigId};
use crate::base::spectrum::SpectralPdf;
use crate::samplers::{Sampler, SamplerInterface};
use crate::{
    base::records::{BsdfLobe, BsdfRecord, Measure},
    base::{
        configparsing::variants::array2f_or_float,
        frame::Frame,
        microfacet::MicrofacetDistributionInterface,
        microfacet::{BeckmannDistribtion, GgxDistribution, MicrofacetDistribution},
        optics::{fresnel, reflect_around, refract_around},
        spectrum::{Spectrum, Zero},
        vector::*,
        Float,
    },
    gen_struct_config,
};
use crate::{test_sample_and_pdf_consistent, test_sample_equal_eval_over_pdf};
use std::fmt::Debug;
#[derive(Debug, Clone)]
pub struct RoughDielectric {
    /// The relative index of refraction
    eta: Float,
    /// Inverse of the relative index of refraction
    inv_eta: Float,
    /// Microfacet distribution model used
    micro_dist: MicrofacetDistribution,
    /// A unique id in sync with the associated configuration
    config_id: TnkiConfigId,
}

gen_struct_config!(RoughDielectricConfig for RoughDielectric, {
    #[serde(deserialize_with = "array2f_or_float")]
    alpha: Vector2f where "default_alpha" = Vector2f::new(0.1,0.1),
    // Extorior medium index of refraction, default = air
    ext_ior : Float where "default_ext_ior" = 1.000277 ,
    // Interior medium index of refraction, default = BK7 borosilicate optical glass
    int_ior : Float where "default_int_ior" = 1.5046 ,
    distribution : String where "default_distribution" = String::from("ggx")
});

impl RoughDielectric {
    pub fn new(config: RoughDielectricConfig) -> RoughDielectric {
        // We clamp the roughness to 1e-4 to avoid floating point issues
        let alpha = Vector2f::new(config.alpha.x.max(1e-4), config.alpha.y.max(1e-4));
        let micro_dist = match config.distribution.as_ref() {
            "ggx" => GgxDistribution::new(alpha.x, alpha.y).into(),
            "beckmann" => BeckmannDistribtion::new(alpha.x, alpha.y).into(),
            _ => {
                panic!("distribution: expects 'ggx' or 'beckmann'")
            }
        };
        let eta = config.int_ior / config.ext_ior;

        RoughDielectric {
            micro_dist,
            eta,
            inv_eta: 1.0 / eta,
            config_id: config.id(),
        }
    }
}

impl BsdfInterface for RoughDielectric {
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

        let (cos_theta_t, fresnel) = fresnel(bsdf_rec.wi.dot(&m), self.eta, self.inv_eta);

        let (wo, weight) = if sampler.next() <= fresnel {
            // Reflected incident direction about m
            let wo = reflect_around(&bsdf_rec.wi, &m);
            bsdf_rec.eta = 1.0;
            bsdf_rec.wo = Some(wo);
            bsdf_rec.sampled_lobe = BsdfLobe::GLOSSY_REFLECTION;

            if Frame::cos_theta(&wo) * Frame::cos_theta(&bsdf_rec.wi) <= 0.0 {
                return Spectrum::zero();
            }

            (wo, 1.0)
        } else {
            // Refracted direction with respect to the halfvector m
            let wo = refract_around(&bsdf_rec.wi, &m, cos_theta_t, self.eta, self.inv_eta);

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
                bsdf_rec.eta = self.eta;
                compression = self.inv_eta;
            } else {
                bsdf_rec.eta = self.inv_eta;
                compression = self.eta;
            };

            if Frame::cos_theta(&wo) * Frame::cos_theta(&bsdf_rec.wi) >= 0.0 {
                return Spectrum::zero();
            }

            (wo, compression * compression)
        };

        // We use visible normal sampling
        let g1 = self.micro_dist.smith_g1(&wo, &m);

        Spectrum::from(weight * g1)
    }

    fn eval(&self, bsdf_rec: &BsdfRecord) -> Spectrum {
        let wo = &bsdf_rec
            .wo
            .expect("Cannot evaluate the record for an unkown outgoing direction");

        if bsdf_rec.measure != Measure::SolidAngle {
            return Spectrum::zero();
        }

        let reflected = Frame::cos_theta(&bsdf_rec.wi) * Frame::cos_theta(wo) > 0.0;

        // We evaluate the reflection/refraction based on which hemisphere both directions are
        let mut wh = if reflected {
            (bsdf_rec.wi + wo).normalize()
        } else {
            if Frame::cos_theta(&bsdf_rec.wi) > 0.0 {
                (bsdf_rec.wi + self.eta * wo).normalize()
            } else {
                (bsdf_rec.wi + self.inv_eta * wo).normalize()
            }
        };

        wh *= Frame::cos_theta(&wh).signum();

        // Compute the fresnel to know if we should sample a reflection or a refraction
        let (_, fresnel) = fresnel(wh.dot(&bsdf_rec.wi), self.eta, self.inv_eta);

        let d = self.micro_dist.eval(&wh);

        if d == 0.0 {
            return Spectrum::zero();
        }
        let g = self.micro_dist.shadow_masking(&bsdf_rec.wi, wo, &wh);

        if reflected {
            // The cos_theta(wo) factor in the denominator cancels out because
            // we evalute eval * cos_theta(wo)
            Spectrum::from(fresnel * g * d / (4.0 * Frame::cos_theta(&bsdf_rec.wi).abs()))
        } else {
            // let compression;
            let eta = if Frame::cos_theta(&bsdf_rec.wi) > 0.0 {
                // compression = self.inv_eta;
                self.eta
            } else {
                // compression = self.eta;
                self.inv_eta
            };

            let denom = bsdf_rec.wi.dot(&wh) + eta * wo.dot(&wh);

            // TODO: add eta factors and compression when not tracing importance

            Spectrum::from(
                (((1.0 - fresnel) * g * d * bsdf_rec.wi.dot(&wh) * wo.dot(&wh))
                    / (Frame::cos_theta(&bsdf_rec.wi) * denom * denom))
                    .abs(),
            )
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

        // We evaluate the reflection/refraction based on which hemisphere both directions are
        let mut wh = if reflected {
            (bsdf_rec.wi + wo).normalize()
        } else {
            if Frame::cos_theta(&bsdf_rec.wi) > 0.0 {
                (bsdf_rec.wi + self.eta * wo).normalize()
            } else {
                (bsdf_rec.wi + self.inv_eta * wo).normalize()
            }
        };

        let jacobian = if reflected {
            1.0 / (4.0 * wo.dot(&wh))
        } else {
            let eta = if Frame::cos_theta(&bsdf_rec.wi) > 0.0 {
                self.eta
            } else {
                self.inv_eta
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

        let (_, fresnel) = fresnel(bsdf_rec.wi.dot(&wh), self.eta, self.inv_eta);

        if reflected {
            SpectralPdf::from((fresnel * micro_facet_pdf * jacobian).abs())
        } else {
            SpectralPdf::from(((1.0 - fresnel) * micro_facet_pdf * jacobian).abs())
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

        let (cos_theta_t, fresnel) = fresnel(bsdf_rec.wi.dot(&m), self.eta, self.inv_eta);

        let micro_facet_pdf = self
            .micro_dist
            .pdf(&(Frame::cos_theta(&bsdf_rec.wi).signum() * bsdf_rec.wi), &m);

        if micro_facet_pdf == 0.0 {
            return (Spectrum::zero(), SpectralPdf::zero());
        }

        let (wo, weight, jacobian_fresnel) = if sampler.next() <= fresnel {
            // Reflected incident direction about m
            let wo = reflect_around(&bsdf_rec.wi, &m);

            bsdf_rec.eta = 1.0;
            bsdf_rec.wo = Some(wo);
            bsdf_rec.sampled_lobe = BsdfLobe::GLOSSY_REFLECTION;

            if Frame::cos_theta(&wo) * Frame::cos_theta(&bsdf_rec.wi) <= 0.0 {
                return (Spectrum::zero(), SpectralPdf::zero());
            }

            let jacobian = 1.0 / (4.0 * wo.dot(&m));

            (wo, 1.0, jacobian * fresnel)
        } else {
            // Refracted direction with respect to the halfvector m
            let wo = refract_around(&bsdf_rec.wi, &m, cos_theta_t, self.eta, self.inv_eta);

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
                bsdf_rec.eta = self.eta;
                compression = self.inv_eta;
            } else {
                bsdf_rec.eta = self.inv_eta;
                compression = self.eta;
            };

            if Frame::cos_theta(&wo) * Frame::cos_theta(&bsdf_rec.wi) >= 0.0 {
                return (Spectrum::zero(), SpectralPdf::zero());
            }

            let denom = bsdf_rec.wi.dot(&m) + bsdf_rec.eta * wo.dot(&m);

            let jacobian = bsdf_rec.eta * bsdf_rec.eta * wo.dot(&m) / (denom * denom);

            (wo, compression * compression, jacobian * (1.0 - fresnel))
        };

        // We use visible normal sampling
        let g1 = self.micro_dist.smith_g1(&wo, &m);

        (
            Spectrum::from(weight * g1),
            SpectralPdf::from((micro_facet_pdf * jacobian_fresnel).abs()),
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

    impl ConfigurableUi for RoughDielectricConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::CtxRef,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.vertical(|ui| {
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

test_sample_equal_eval_over_pdf!(
    RoughDielectric,
    RoughDielectricConfig::default(),
    1000,
    1e-5
);
test_sample_and_pdf_consistent!(RoughDielectric, RoughDielectricConfig::default(), 100, 1e-3);
