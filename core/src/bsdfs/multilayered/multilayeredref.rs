use crate::{
    base::{
        configparsing::{variants::from_microfacet_dist_type, Configurable, TnkiConfigId},
        frame::Frame,
        microfacet::{MicrofacetDist, MicrofacetDistInterface, MicrofacetDistType},
        optics::{fresnel, fresnel_complex_exact, reflect_around, refract_around},
        random::pcg32_thread_rng,
        records::{BsdfLobe, BsdfRecord, ItsRecord, Measure},
        spectrum::{SpectralPdf, Spectrum, Zero},
        vector::{Vector2f, Vector3f},
        Float, Int, EPSILON,
    },
    bsdfs::BsdfInterface,
    gen_struct_config,
    samplers::Sampler,
    textures::TextureInterface,
};

use crate::rand::Rng;

#[cfg(feature = "rgb")]
use crate::base::spectrum::SampledWavelengths;

use std::fmt::Debug;

use super::{BsdfLayer, BsdfLayerConfig};

#[derive(Debug)]
pub struct MultiLayeredRef {
    dist_type: MicrofacetDistType,
    /// External IoR
    eta_ext: Float,
    /// Layers with different thickness and iors
    layers: Vec<BsdfLayer>,
    /// Maximum number of bounces for the internal random walk
    max_bounces: Int,
    /// A unique id in sync with the associated configuration
    config_id: TnkiConfigId,
}

impl Clone for MultiLayeredRef {
    fn clone(&self) -> Self {
        Self {
            dist_type: self.dist_type.clone(),
            eta_ext: self.eta_ext.clone(),
            layers: self.layers.clone(),
            max_bounces: self.max_bounces.clone(),
            config_id: self.config_id.clone(),
        }
    }
}

gen_struct_config!(MultiLayeredRefConfig for MultiLayeredRef, {
    eta_ext: Float = 1.0,
    max_bounces : Int = 100,
    #[serde(deserialize_with = "from_microfacet_dist_type")]
    distribution : MicrofacetDistType = MicrofacetDistType::Ggx,
    layers: Vec<BsdfLayerConfig> = vec![BsdfLayerConfig::default()],
});

impl MultiLayeredRef {
    fn sample_rough_dielectric(
        &self,
        wi: &Vector3f,
        eta: Float,
        micro_dist: &MicrofacetDist,
        sample: &Vector3f,
        wo_sampled: &mut Vector3f,
        is_reflected: &mut bool,
    ) -> Spectrum {
        let inv_eta = 1.0 / eta;
        // Sample the distribution of visible microfacet normal
        let m = micro_dist.sample(&(Frame::cos_theta(&wi).signum() * wi), sample.xy());

        // Avoids a rare case where the normal constructed had infinite slope
        if !m.x.is_finite() || !m.y.is_finite() {
            return Spectrum::zero();
        }

        let (cos_theta_t, fresnel) = fresnel(wi.dot(&m), eta, inv_eta);

        let micro_facet_pdf = micro_dist.pdf(&(Frame::cos_theta(&wi).signum() * wi), &m);

        if micro_facet_pdf == 0.0 {
            return Spectrum::zero();
        }

        let (wo, weight) = if sample.z <= fresnel {
            // Reflected incident direction about m
            let wo = reflect_around(&wi, &m);

            // bsdf_rec.eta = 1.0;
            *wo_sampled = wo;
            // bsdf_rec.sampled_lobe = BsdfLobe::GLOSSY_REFLECTION;
            *is_reflected = true;

            if Frame::cos_theta(&wo) * Frame::cos_theta(&wi) <= 0.0 {
                return Spectrum::zero();
            }

            (wo, 1.0)
        } else {
            // Refracted direction with respect to the halfvector m
            let wo = refract_around(&wi, &m, cos_theta_t, eta, inv_eta);

            *wo_sampled = wo;
            // sampled_lobe = BsdfLobe::GLOSSY_TRANSMISSION;
            *is_reflected = false;

            /*
             *  When a transmission occurs we need to rescale the radiance to take into
             *  account the solid angle compression. This usually cancels out along a path
             *  but can lead to small errors in certain setups.
             *  TODO: only apply the compression for radiance, i.e. not for importance when light tracing
             */
            let compression;
            if cos_theta_t < 0.0 {
                // bsdf_rec.eta = eta;
                compression = inv_eta;
            } else {
                // bsdf_rec.eta = inv_eta;
                compression = eta;
            };

            if Frame::cos_theta(&wo) * Frame::cos_theta(&wi) >= 0.0 {
                return Spectrum::zero();
            }

            (wo, compression * compression)
        };

        // We use visible normal sampling
        let g1 = micro_dist.smith_g1(&wo, &m);

        Spectrum::from(weight * g1)
    }

    fn sample_rough_conductor(
        &self,
        wi: &Vector3f,
        eta: &Spectrum,
        kappa: &Spectrum,
        micro_dist: &MicrofacetDist,
        sample: &Vector2f,
        wo_sampled: &mut Vector3f,
    ) -> Spectrum {
        // If the incident direction is not in the right hemisphere
        if Frame::cos_theta(&wi) <= 0.0 {
            return Spectrum::zero();
        }

        // bsdf_rec.eta = 1.0;

        // Sample the distribution of visible microfacet normal
        let m = micro_dist.sample(&wi, sample.xy());

        // Avoids a rare case where the normal constructed had infinite slope
        if !m.x.is_finite() || !m.y.is_finite() {
            return Spectrum::zero();
        }

        // Reflected incident direction about m
        let wo = reflect_around(&wi, &m);
        *wo_sampled = wo;
        // bsdf_rec.sampled_lobe = BsdfLobe::GLOSSY_REFLECTION;

        if Frame::cos_theta(&wo) <= 0.0 {
            return Spectrum::zero();
        }

        let g_wo = micro_dist.smith_g1(&wo, &m);
        let f: Spectrum = fresnel_complex_exact(wi.dot(&m), &eta, &kappa);
        let d = micro_dist.eval(&m);

        if d == 0.0 {
            return Spectrum::zero();
        }

        f * g_wo
    }

    fn eval_rough_dielectric(
        &self,
        wi: &Vector3f,
        wo: &Vector3f,
        eta: Float,
        micro_dist: &MicrofacetDist,
    ) -> Spectrum {
        let inv_eta = 1.0 / eta;
        let reflected = Frame::cos_theta(&wi) * Frame::cos_theta(wo) > 0.0;

        // We evaluate the reflection/refraction based on which hemisphere both directions are
        let mut wh = if reflected {
            (wi + wo).normalize()
        } else {
            if Frame::cos_theta(&wi) > 0.0 {
                (wi + eta * wo).normalize()
            } else {
                (wi + 1.0 / eta * wo).normalize()
            }
        };

        wh *= Frame::cos_theta(&wh).signum();

        // Compute the fresnel to know if we should sample a reflection or a refraction
        let (_, fresnel) = fresnel(wh.dot(&wi), eta, inv_eta);

        let d = micro_dist.eval(&wh);

        if d == 0.0 {
            return Spectrum::zero();
        }
        let g = micro_dist.shadow_masking(&wi, wo, &wh);

        if reflected {
            // The cos_theta(wo) factor in the denominator cancels out because
            // we evalute eval * cos_theta(wo)
            Spectrum::from(fresnel * g * d / (4.0 * Frame::cos_theta(&wi).abs()))
        } else {
            // let compression;
            let eta = if Frame::cos_theta(&wi) > 0.0 {
                // compression = self.inv_eta;
                eta
            } else {
                // compression = self.eta;
                inv_eta
            };

            let denom = wi.dot(&wh) + eta * wo.dot(&wh);

            // TODO: add eta factors and compression when not tracing importance

            Spectrum::from(
                (((1.0 - fresnel) * g * d * wi.dot(&wh) * wo.dot(&wh))
                    / (Frame::cos_theta(&wi) * denom * denom))
                    .abs(),
            )
        }
    }

    fn eval_rough_conductor(
        &self,
        wi: &Vector3f,
        wo: &Vector3f,
        eta: &Spectrum,
        kappa: &Spectrum,
        micro_dist: &MicrofacetDist,
    ) -> Spectrum {
        // Compute half-vector
        let wh = (wi + wo).normalize();

        let d = micro_dist.eval(&wh);

        if d == 0.0 {
            return Spectrum::zero();
        }
        let g = micro_dist.shadow_masking(wi, wo, &wh);
        let f: Spectrum = fresnel_complex_exact(wi.dot(&wh), eta, kappa);

        // The cos_theta(wo) factor in the denominator cancels out because
        // we evalute eval * cos_theta(wo)
        f * g * d / (4.0 * Frame::cos_theta(&wi))
    }

    fn pdf_rough_dielectric(
        &self,
        wi: Vector3f,
        wo: Vector3f,
        eta: Float,
        micro_dist: MicrofacetDist,
    ) -> SpectralPdf {
        let inv_eta = 1.0 / eta;

        let reflected = Frame::cos_theta(&wi) * Frame::cos_theta(&wo) > 0.0;

        // We evaluate the reflection/refraction based on which hemisphere both directions are
        let mut wh = if reflected {
            (wi + wo).normalize()
        } else {
            if Frame::cos_theta(&wi) > 0.0 {
                (wi + eta * wo).normalize()
            } else {
                (wi + inv_eta * wo).normalize()
            }
        };

        let jacobian = if reflected {
            1.0 / (4.0 * wo.dot(&wh))
        } else {
            let eta_local = if Frame::cos_theta(&wi) > 0.0 {
                eta
            } else {
                inv_eta
            };
            let denom = wi.dot(&wh) + eta_local * wo.dot(&wh);

            (eta_local * eta_local * wo.dot(&wh)) / (denom * denom)
        };

        // Flip to be on macrosurface side
        wh *= Frame::cos_theta(&wh).signum();

        let micro_facet_pdf = micro_dist.pdf(&(Frame::cos_theta(&wi).signum() * wi), &wh);

        if micro_facet_pdf == 0.0 {
            return SpectralPdf::zero();
        }

        let (_, fresnel) = fresnel(wi.dot(&wh), eta, inv_eta);

        if reflected {
            SpectralPdf::from((fresnel * micro_facet_pdf * jacobian).abs())
        } else {
            SpectralPdf::from(((1.0 - fresnel) * micro_facet_pdf * jacobian).abs())
        }
    }

    fn pdf_rough_conductor(
        &self,
        wi: Vector3f,
        wo: Vector3f,
        micro_dist: MicrofacetDist,
    ) -> SpectralPdf {
        let m = (wi + wo).normalize();

        let d = micro_dist.eval(&m);
        let g_wi = micro_dist.smith_g1(&wi, &m);

        if d == 0.0 {
            return SpectralPdf::zero();
        }

        // PDF_visible / jacobian , jacobian = wi.dot(&m).abs()
        SpectralPdf::from(d * g_wi / (4.0 * Frame::cos_theta(&wi)))
    }
}

impl From<MultiLayeredRefConfig> for MultiLayeredRef {
    fn from(config: MultiLayeredRefConfig) -> MultiLayeredRef {
        let config_id = config.id();

        MultiLayeredRef {
            eta_ext: config.eta_ext,
            dist_type: config.distribution,
            layers: config
                .layers
                .into_iter()
                .map(|layer_config| layer_config.into())
                .collect(),
            max_bounces: config.max_bounces,
            config_id,
        }
    }
}

impl BsdfInterface for MultiLayeredRef {
    fn sample_and_pdf(
        &self,
        bsdf_rec: &mut BsdfRecord,
        _sampler: &mut Sampler,
    ) -> (Spectrum, SpectralPdf) {
        if Frame::cos_theta(&bsdf_rec.wi) < 0.0 {
            return (Spectrum::zero(), SpectralPdf::zero());
        }
        /* Characteristics of the photon: direction, energy, position in the layered
         * structure. */
        let mut wi = bsdf_rec.wi.clone();
        let mut index: Int = 0;
        let mut bounces = 0;
        let mut e = Spectrum::repeat(1.0);
        let mut is_going_up = false;

        /* Start the iteration loop */
        while bounces < self.max_bounces {
            // Get info about layer
            let idx = index as usize;
            let alpha_x = self.layers[idx].alpha.x;
            let alpha_y = self.layers[idx].alpha.y;
            let ext_eta = if idx == 0 {
                Spectrum::from(self.eta_ext)
            } else {
                self.layers[idx - 1].eta.eval(bsdf_rec.its)
            };
            let int_eta = self.layers[idx].eta.eval(bsdf_rec.its);

            let eta = int_eta / ext_eta;
            let kappa = self.layers[idx].kappa.eval(bsdf_rec.its) / ext_eta;
            let micro_dist = MicrofacetDist::new(alpha_x, alpha_y, self.dist_type);

            /* Get the next interaction with the layer */
            let mut wo = Vector3f::zero();
            if kappa.is_zero() {
                // Dielectric
                let mut is_reflected = true;
                let mut rand = pcg32_thread_rng();
                let sample = Vector3f::new(rand.gen(), rand.gen(), rand.gen());

                // the sampling takes care of inverting eta given cosTheta(wi)'s sign
                e *= self.sample_rough_dielectric(
                    &wi,
                    eta.mean(),
                    &micro_dist,
                    &sample,
                    &mut wo,
                    &mut is_reflected,
                );
                if is_reflected {
                    is_going_up = !is_going_up;
                }
            } else {
                // Conductor
                let mut rand = pcg32_thread_rng();
                let sample = Vector2f::new(rand.gen(), rand.gen());
                e *= self.sample_rough_conductor(&wi, &eta, &kappa, &micro_dist, &sample, &mut wo);

                is_going_up = !is_going_up;
            }

            if e.is_zero() {
                return (Spectrum::zero(), SpectralPdf::zero());
            }

            /* If the ray continues its travel, updates its parameters and revert it for the next layer interaction*/
            wi = -wo;

            bounces += 1;

            /* Update transport information */
            index += if is_going_up { -1 } else { 1 };

            // Check if the photon is leaving the layer. This is the only
            // 'winning' situation where we have to record an outgoing direction.
            if index < 0 {
                // if we are leaving the layer invert the outgoing direction to counter the
                // after layer interaction
                bsdf_rec.wo = Some(-wi);
                bsdf_rec.eta = 1.0;
                bsdf_rec.sampled_lobe = BsdfLobe::GLOSSY_REFLECTION;
                let mut pdf = self.pdf(bsdf_rec);
                if pdf.is_zero() {
                    // pdf cannot be null
                    pdf = SpectralPdf::from(1.0);
                }

                return (e, pdf);
            } else if index >= self.layers.len() as Int {
                return (Spectrum::zero(), SpectralPdf::from(0.0));
            }
        }

        return (Spectrum::zero(), SpectralPdf::zero());
    }

    fn eval(&self, bsdf_rec: &BsdfRecord) -> Spectrum {
        let wo = &bsdf_rec
            .wo
            .expect("Cannot evaluate the record for an unkown outgoing direction");

        if bsdf_rec.measure != Measure::SolidAngle
            || Frame::cos_theta(&bsdf_rec.wi) <= 0.0
            || Frame::cos_theta(&wo) <= 0.0
        {
            return Spectrum::zero();
        }

        let mut wi = bsdf_rec.wi;
        let mut index: Int = 0;
        let mut bounces = 0;
        let mut e = Spectrum::from(1.0); // Energy throughput
        let mut f = Spectrum::zero(); // bsdfValue * cosTheta = eval
        let mut is_going_up = false; // boolean indicating if ray is going deeper in the layers or not

        /* Start the iteration loop */
        while bounces < self.max_bounces || self.max_bounces == -1 {
            /* Obtain the material information */
            let idx = index as usize;
            let alpha_x = self.layers[idx].alpha.x;
            let alpha_y = self.layers[idx].alpha.y;
            let ext_eta = if idx == 0 {
                Spectrum::from(self.eta_ext)
            } else {
                self.layers[idx - 1].eta.eval(bsdf_rec.its)
            };
            let int_eta = self.layers[idx].eta.eval(bsdf_rec.its);

            let eta = int_eta / ext_eta;
            let kappa = self.layers[idx].kappa.eval(bsdf_rec.its) / ext_eta;
            let micro_dist = MicrofacetDist::new(alpha_x, alpha_y, self.dist_type);

            /* Next Event Estimation */
            if index == 0 {
                if kappa.is_zero() {
                    // Dielectric
                    f += e * self.eval_rough_dielectric(&wi, wo, eta.mean(), &micro_dist);
                } else {
                    // Conductor
                    f += e * self.eval_rough_conductor(&wi, wo, &eta, &kappa, &micro_dist);
                }
            }

            /* Get the next interaction with the layer */
            let mut wo_sampled = Vector3f::zero();
            if kappa.is_zero() {
                let mut rand = pcg32_thread_rng();
                let sample = Vector3f::new(rand.gen(), rand.gen(), rand.gen());
                let mut is_reflected = true;

                // the sampling takes care of inverting eta given cosTheta(wi)'s sign
                e *= self.sample_rough_dielectric(
                    &wi,
                    eta.mean(),
                    &micro_dist,
                    &sample,
                    &mut wo_sampled,
                    &mut is_reflected,
                );

                if is_reflected {
                    is_going_up = !is_going_up;
                }
            } else {
                let mut rand = pcg32_thread_rng();
                let sample = Vector2f::new(rand.gen(), rand.gen());
                e *= self.sample_rough_conductor(
                    &wi,
                    &eta,
                    &kappa,
                    &micro_dist,
                    &sample,
                    &mut wo_sampled,
                );
                is_going_up = !is_going_up;
            }

            if e.is_zero() {
                return Spectrum::zero();
            }

            /* If the ray continues its travel, updates its parameters and revert it for the next layer interaction*/
            wi = -wo_sampled;
            bounces += 1;

            /* Update transport information */
            index += if is_going_up { -1 } else { 1 };

            // Check if the photon is leaving the layer. This is the only
            // 'winning' situation where we have to record an outgoing direction.
            if index < 0 || index >= self.layers.len() as Int || e.is_zero() {
                assert!(f.is_finite());
                return f;
            }
        }
        return f;
    }

    /// Returns the pdf of the first layer as an approximation  
    fn pdf(&self, bsdf_rec: &BsdfRecord) -> SpectralPdf {
        // The first layer properties are at index 1 for eta and kappa
        // and index 0 for the roughness
        let alpha_x = self.layers[0].alpha.x;
        let alpha_y = self.layers[0].alpha.y;
        let ext_eta = self.eta_ext;

        let int_eta = self.layers[0].eta.eval(bsdf_rec.its);

        let eta = int_eta / ext_eta;
        let kappa = self.layers[0].kappa.eval(bsdf_rec.its) / ext_eta;
        let micro_dist = MicrofacetDist::new(alpha_x, alpha_y, self.dist_type);

        /* A small epsilon is added to the pdf*/
        if kappa.is_zero() {
            // Dielectric
            return self.pdf_rough_dielectric(
                bsdf_rec.wi,
                bsdf_rec.wo.unwrap(),
                eta.mean(),
                micro_dist,
            ) + EPSILON;
        } else {
            // Conductor
            return self.pdf_rough_conductor(bsdf_rec.wi, bsdf_rec.wo.unwrap(), micro_dist)
                + EPSILON;
        }
    }

    fn lobes(&self, _its: &ItsRecord) -> BsdfLobe {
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
        base::configparsing::ui::{update_on_drag_or_lost_focus, ConfigurableUi, UpdateWith},
        scene::SceneEdit,
    };
    use std::collections::HashMap;

    impl UpdateWith<MultiLayeredRefConfig> for MultiLayeredRef {}

    impl ConfigurableUi for MultiLayeredRefConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.group(|ui| {
                ui.horizontal(|ui| {
                    ui.label("max bounces :");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.max_bounces)
                                .clamp_range(-1..=Int::MAX)
                                .speed(1),
                        )
                        .on_hover_text("'-1' indicates an unbounded max depth"),
                        &mut update_parent,
                    );
                });

                ui.colored_label(egui::Color32::from_rgb(100, 150, 250), "\tlayers");
                ui.add_space(-4.0);
                ui.separator();

                ui.horizontal(|ui| {
                    ui.label("eta ext :");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.eta_ext)
                                .clamp_range(0.0..=Float::MAX)
                                .speed(0.05),
                        ),
                        &mut update_parent,
                    );
                });

                ui.separator();

                let mut remove_layer_idx = usize::MAX;

                for (idx, layer_config) in self.layers.iter_mut().enumerate() {
                    ui.horizontal(|ui| {
                        if ui
                            .add(egui::Button::new(
                                egui::RichText::new("🗑")
                                    .color(egui::Color32::from_rgb(200, 100, 100)),
                            ))
                            .on_hover_text("Remove the layer")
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

                if ui.button("➕ Layer").on_hover_text("Add a layer").clicked() {
                    self.layers.push(BsdfLayerConfig::default());
                    update_parent = true;
                }
            });

            update_parent
        }
    }
}
