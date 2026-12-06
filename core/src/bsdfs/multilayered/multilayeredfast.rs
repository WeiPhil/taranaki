use crate::{
    base::{
        configparsing::{Configurable, TnkiConfigId},
        frame::Frame,
        microfacet::{MicrofacetDist, MicrofacetDistInterface, MicrofacetDistType},
        optics::{fresnel, fresnel_complex_exact, reflect_around},
        records::{BsdfLobe, BsdfRecord, ItsRecord, Measure},
        spectrum::{SpectralPdf, Spectrum, Zero},
        vector::{Vector2f, Vector3f},
        Float, ScalarFloat,
    },
    bsdfs::BsdfInterface,
    gen_struct_config,
    samplers::{Sampler, SamplerInterface},
    textures::TextureInterface,
    test_sample_and_pdf_consistent, test_sample_equal_eval_over_pdf,
};

use std::fmt::Debug;

use super::{BsdfLayer, BsdfLayerConfig};

#[derive(Debug, Clone)]
pub struct MultiLayeredFast {
    /// External IoR
    eta_ext: ScalarFloat,
    /// Layers with different thickness and iors
    layers: Vec<BsdfLayer>,
    /// A unique id in sync with the associated configuration
    config_id: TnkiConfigId,
}

gen_struct_config!(MultiLayeredFastConfig for MultiLayeredFast, {
    eta_ext: ScalarFloat = 1.0,
    layers: Vec<BsdfLayerConfig> = vec![BsdfLayerConfig::default()],
});

const CONST_A: ScalarFloat = 1.28809776;
const CONST_B: ScalarFloat = 1.31699416;

fn roughness_to_variance(a: Float) -> Float {
    let a = a.clamp(0.0, 0.9999);
    let a_pow = a.powf(CONST_A);
    (1.0 + (CONST_B * a_pow) / (1.0 - a_pow)).ln()
}

fn variance_to_roughness(v: Float) -> Float {
    let c = v.exp() - 1.0;
    if c.is_infinite() {
        Float::from(1.0)
    } else {
        (c / (c + CONST_B)).powf(1.0 / CONST_A)
    }
}

impl MultiLayeredFast {
    /* Trace moment analysis in the layer structure for a given input angle
     */
    pub fn compute_adding_doubling(
        &self,
        wi: &Vector3f,
        wh: &Vector3f,
        its: &ItsRecord,
    ) -> (Vec<Spectrum>, Vec<Vector2f>) {
        /* Init per layer coefficients to zero */

        let mut coeffs = vec![Spectrum::zero(); self.layers.len()];
        let mut alphas = vec![Vector2f::zero(); self.layers.len()];

        let mut cos_theta_i = wi.dot(wh);
        let mut cos_theta_t;

        /* Define the different global terms for the adding-doubling */
        let mut r0i = Spectrum::zero();
        let mut ri0 = Spectrum::zero();
        let mut t0i = Spectrum::from(1.0);
        let mut ti0 = Spectrum::from(1.0);
        let mut s_r0i = Vector2f::new(0.0, 0.0);
        let mut s_ri0 = Vector2f::new(0.0, 0.0);
        let mut s_t0i = Vector2f::new(0.0, 0.0);
        let mut s_ti0 = Vector2f::new(0.0, 0.0);

        let (mut j0i, mut ji0) = (Float::from(1.0), Float::from(1.0));

        /* Iterate on all the layers and apply the adding-doubling equations */
        for i in 0..self.layers.len() {
            /* Parse layer interface's data */

            // Layer interface's roughness
            let alpha_x = self.layers[i].alpha.x;
            let alpha_y = self.layers[i].alpha.y;
            let ext_eta = if i == 0 {
                Spectrum::from(self.eta_ext)
            } else {
                self.layers[i - 1].eta.eval(its)
            };
            let int_eta = self.layers[i].eta.eval(its);

            // Evaluate the potentially complex IOR.
            // In case the IOR is real, we only need a letting point value for Snell's law.
            let eta = int_eta / ext_eta;
            let inv_eta = ext_eta / int_eta;
            let eta_f = eta.mean();
            let inv_eta_f = inv_eta.mean();
            let kappa = self.layers[i].kappa.eval(its) / ext_eta;

            /* Define the different local terms for the adding-doubling */
            let (r12, r21, mut t12, t21);

            let s_r12;
            let s_r21;
            let mut s_t12 = Vector2f::new(0.0, 0.0);
            let mut s_t21 = Vector2f::new(0.0, 0.0);

            let mut j12 = Float::from(1.0);
            let mut j21 = Float::from(1.0);

            /* Evaluate Snell' law */
            let sin_theta_i = (1.0 - cos_theta_i * cos_theta_i).sqrt();
            let sin_theta_t = sin_theta_i * inv_eta_f;
            cos_theta_t = if sin_theta_t <= 1.0 {
                (1.0 - sin_theta_t * sin_theta_t).sqrt()
            } else {
                Float::from(-1.0)
            };

            /* Ray is not block by conducting interface or total reflection */
            let has_transmissive = cos_theta_t > 0.0 && kappa.is_zero();

            /* Evaluate interface variance term */
            s_r12 = Vector2f::new(
                roughness_to_variance(alpha_x),
                roughness_to_variance(alpha_y),
            );
            s_r21 = s_r12;

            // Calculate variance transmitted from interface's roughness
            if has_transmissive {
                // accounting for the angular width scale of the transmitted lobe
                // affecting roughness
                s_t12 = Vector2f::new(
                    roughness_to_variance(
                        alpha_x * 0.5 * (cos_theta_t * eta_f - cos_theta_i).abs()
                            / (cos_theta_t * eta_f),
                    ),
                    roughness_to_variance(
                        alpha_y * 0.5 * (cos_theta_t * eta_f - cos_theta_i).abs()
                            / (cos_theta_t * eta_f),
                    ),
                );

                s_t21 = Vector2f::new(
                    roughness_to_variance(
                        alpha_x * 0.5 * (cos_theta_i * inv_eta_f - cos_theta_t).abs()
                            / (cos_theta_i * inv_eta_f),
                    ),
                    roughness_to_variance(
                        alpha_y * 0.5 * (cos_theta_i * inv_eta_f - cos_theta_t).abs()
                            / (cos_theta_i * inv_eta_f),
                    ),
                );

                // Scale due to the interface
                j12 = (cos_theta_t / cos_theta_i) * eta_f;
                j21 = 1.0 / j12;
            }

            /* Evaluate the reflection coefficent r12 and the transmission coefficient t12 */
            if kappa.is_zero() {
                r12 = fresnel(cos_theta_i, eta_f, inv_eta_f).0 * Spectrum::from(1.0);
                t12 = Spectrum::from(1.0) - r12;
            } else {
                r12 = fresnel_complex_exact(cos_theta_i, &eta, &kappa);
                t12 = Spectrum::zero();
            };

            if has_transmissive {
                r21 = r12;
                t21 = t12;
            } else {
                r21 = Spectrum::zero();
                t21 = Spectrum::zero();
                t12 = Spectrum::zero();
            }

            /* Note: we do not evaluate the TIR and FGD terms: we found that for the
             * Mitsuba implementation they did not provide any benefit.
             */
            /* Multiple scattering forms */
            let denom = Spectrum::from(1.0) - ri0 * r12;
            let denom_mean = denom.mean();
            let (m_r0i, m_ri0, m_rr);
            if denom_mean <= 0.0 {
                m_r0i = Spectrum::zero();
                m_ri0 = Spectrum::zero();
                m_rr = Spectrum::zero();
            } else {
                m_r0i = (t0i * r12 * ti0) / denom;
                m_ri0 = (t21 * ri0 * t12) / denom;
                m_rr = (ri0 * r12) / denom;
            }

            // Evaluate the adding operator on the energy
            let e_r0i = r0i + m_r0i;
            let e_t0i = (t0i * t12) / denom;
            let e_ri0 = r21 + m_ri0;
            let e_ti0 = (t21 * ti0) / denom;

            // Scalar forms for the spectral quantities
            let r0i_mean = r0i.mean();
            let e_r0i_mean = e_r0i.mean();
            let e_ri0_mean = e_ri0.mean();
            let m_r0i_mean = m_r0i.mean();
            let m_ri0_mean = m_ri0.mean();
            let m_rr_mean = m_rr.mean();
            let r21 = r21.mean();

            /* Evaluate the adding operator on the normalized variance */
            let mut s_r0i_tmp = r0i_mean * s_r0i
                + m_r0i_mean * (s_ti0 + j0i * (s_t0i + s_r12 + m_rr_mean * (s_r12 + s_ri0)));
            let s_t0i_tmp = j12 * s_t0i + s_t12 + j12 * (s_r12 + s_ri0) * m_rr_mean;
            let mut s_ri0_tmp = r21 * s_r21
                + m_ri0_mean * (s_t12 + j12 * (s_t21 + s_ri0 + m_rr_mean * (s_r12 + s_ri0)));
            let s_ti0_tmp = ji0 * s_t21 + s_ti0 + ji0 * (s_r12 + s_ri0) * m_rr_mean;

            s_r0i_tmp = if e_r0i_mean > 0.0 {
                s_r0i_tmp / e_r0i_mean
            } else {
                Vector2f::zero()
            };
            s_ri0_tmp = if e_ri0_mean > 0.0 {
                s_ri0_tmp / e_ri0_mean
            } else {
                Vector2f::zero()
            };

            /* Store the coefficient and variance */
            if m_r0i_mean > 0.0 {
                coeffs[i] = m_r0i;
                let sigma_i = s_ti0 + j0i * (s_t0i + s_r12 + m_rr_mean * (s_r12 + s_ri0));
                alphas[i] = Vector2f::new(
                    variance_to_roughness(sigma_i.x),
                    variance_to_roughness(sigma_i.y),
                );
            } else {
                coeffs[i] = Spectrum::zero();
                alphas[i] = Vector2f::zero();
            }

            /* Update energy */
            r0i = e_r0i;
            t0i = e_t0i;
            ri0 = e_ri0;
            ti0 = e_ti0;

            /* Update mean */
            cos_theta_i = cos_theta_t;

            /* Update variance */
            s_r0i = s_r0i_tmp;
            s_t0i = s_t0i_tmp;
            s_ri0 = s_ri0_tmp;
            s_ti0 = s_ti0_tmp;

            /* Update jacobian */
            j0i *= j12;
            ji0 *= j21;

            /* Escape if a conductor is present */
            if !has_transmissive {
                return (coeffs, alphas);
            }
        }
        (coeffs, alphas)
    }
}

impl From<MultiLayeredFastConfig> for MultiLayeredFast {
    fn from(config: MultiLayeredFastConfig) -> MultiLayeredFast {
        let config_id = config.id();

        MultiLayeredFast {
            eta_ext: config.eta_ext,
            layers: config
                .layers
                .into_iter()
                .map(|layer_config| layer_config.into())
                .collect(),
            config_id,
        }
    }
}

impl BsdfInterface for MultiLayeredFast {
    fn sample_and_pdf(
        &self,
        bsdf_rec: &mut BsdfRecord,
        sampler: &mut Sampler,
    ) -> (Spectrum, SpectralPdf) {
        if bsdf_rec.measure != Measure::SolidAngle || Frame::cos_theta(&bsdf_rec.wi) <= 0.0 {
            return (Spectrum::zero(), SpectralPdf::zero());
        }

        let (coeffs, alphas) =
            self.compute_adding_doubling(&bsdf_rec.wi, &Vector3f::new(0.0, 0.0, 1.0), bsdf_rec.its);

        for coeff in &coeffs {
            if !coeff.is_finite() {
                dbg!(&coeff);
            }
        }

        /* Convert Spectral coefficients to lets to select BRDF lobe to sample */
        let mut weights = vec![Float::from(0.0); self.layers.len()];
        let mut cum_w = 0.0;
        for i in 0..self.layers.len() {
            weights[i] = coeffs[i].mean();
            cum_w += weights[i];
        }

        /* Select a random BRDF lobe */
        let mut sel_w = sampler.next() * cum_w - weights[0];
        let mut sel_i = 0;
        loop {
            if sel_w <= 0.0 || sel_i >= self.layers.len() {
                break;
            }
            sel_w -= weights[sel_i + 1];
            sel_i += 1;
        }

        /* Sample a microfacet normal */
        let micro_dist =
            MicrofacetDist::new(alphas[sel_i].x, alphas[sel_i].y, MicrofacetDistType::Ggx);
        let m = micro_dist.sample(&bsdf_rec.wi, sampler.next_2d());
        let mut pdf = micro_dist.pdf(&bsdf_rec.wi, &m);

        /* Perfect specular reflection based on the microfacet normal */
        bsdf_rec.wo = Some(reflect_around(&bsdf_rec.wi, &m));
        if Frame::cos_theta(&bsdf_rec.wo.unwrap()) <= 0.0 || pdf <= 0.0 {
            return (Spectrum::zero(), SpectralPdf::zero());
        }

        bsdf_rec.eta = Float::from(1.0);
        bsdf_rec.sampled_lobe = BsdfLobe::GLOSSY_REFLECTION;

        /* Evaluate the MIS 'pdf' using the balance heuristic */
        pdf = Float::from(0.0);
        for i in 0..self.layers.len() {
            let micro_dist = MicrofacetDist::new(alphas[i].x, alphas[i].y, MicrofacetDistType::Ggx);
            let dg = micro_dist.eval(&m) * micro_dist.smith_g1(&bsdf_rec.wi, &m)
                / (4.0 * Frame::cos_theta(&bsdf_rec.wi));
            pdf += (weights[i] / cum_w) * dg;
        }

        /* Evaluate the BRDF and the final weight */
        let r = self.eval(bsdf_rec);
        assert!(r.is_finite());

        if pdf > 0.0 {
            (r / pdf, SpectralPdf::from(pdf))
        } else {
            (Spectrum::zero(), SpectralPdf::zero())
        }
    }

    fn eval(&self, bsdf_rec: &BsdfRecord) -> Spectrum {
        let wo = &bsdf_rec
            .wo
            .expect("Cannot evaluate the record for an unkown outgoing direction");

        if bsdf_rec.measure != Measure::SolidAngle
            || Frame::cos_theta(&bsdf_rec.wi) <= 0.0
            || Frame::cos_theta(wo) <= 0.0
        {
            return Spectrum::zero();
        }

        /* Constants */
        let wh = (wo + bsdf_rec.wi).normalize();

        /* Result */
        let mut res = Spectrum::zero();

        /* Evaluate the adding method to get coeffs and variances */
        let (coeffs, alphas) = self.compute_adding_doubling(&bsdf_rec.wi, &wh, bsdf_rec.its);

        /* Sum the contribution of all the interfaces */
        for index in 0..self.layers.len() {
            // Skip zero contributions
            if coeffs[index].is_zero() {
                continue;
            }

            // Evaluate microfacet model
            let micro_dist =
                MicrofacetDist::new(alphas[index].x, alphas[index].y, MicrofacetDistType::Ggx);
            let d = micro_dist.eval(&wh);
            let g = micro_dist.shadow_masking(&bsdf_rec.wi, wo, &wh);

            // Add to the contribution
            res += d * g * coeffs[index] / (4.0 * Frame::cos_theta(&bsdf_rec.wi));
        }

        assert!(res.is_finite());
        res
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

        /* Calculate the reflection half-vector */
        let wh = (wo + bsdf_rec.wi).normalize();

        /* Evaluate the adding method to get coeffs and variances */

        let (coeffs, alphas) =
            self.compute_adding_doubling(&bsdf_rec.wi, &Vector3f::new(0.0, 0.0, 1.0), bsdf_rec.its);

        /* Convert Spectral coefficients to let for pdf weighting */
        let mut pdf = 0.0;
        let mut cum_w = 0.0;
        for i in 0..self.layers.len() {
            // Skip zero contributions
            if coeffs[i].is_zero() {
                continue;
            }

            /* Evaluate weight */
            let weight = coeffs[i].mean();
            cum_w += weight;

            /* Generate NDF */
            let micro_dist = MicrofacetDist::new(alphas[i].x, alphas[i].y, MicrofacetDistType::Ggx);

            /* Evaluate the pdf */
            let dg = micro_dist.eval(&wh) * micro_dist.smith_g1(&bsdf_rec.wi, &wh)
                / (4.0 * Frame::cos_theta(&bsdf_rec.wi));
            pdf += weight * dg;
        }

        if cum_w > 0.0 {
            SpectralPdf::from(pdf / cum_w)
        } else {
            SpectralPdf::zero()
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

    impl UpdateWith<MultiLayeredFastConfig> for MultiLayeredFast {}

    impl ConfigurableUi for MultiLayeredFastConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::Context,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.group(|ui| {
                ui.colored_label(egui::Color32::from_rgb(100, 150, 250), "\tlayers");
                ui.add_space(-4.0);
                ui.separator();

                ui.horizontal(|ui| {
                    ui.label("eta ext :");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.eta_ext)
                                .clamp_range(0.0..=ScalarFloat::MAX)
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
                        ui.collapsing(format!("Layer {:?}", idx + 1), |ui| {
                            if layer_config.configurable_ui(ui, ctx, scene_edits) {
                                update_parent = true;
                            }
                        });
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

test_sample_equal_eval_over_pdf!(MultiLayeredFast, MultiLayeredFastConfig::default(), 1000, 1e-5);
test_sample_and_pdf_consistent!(MultiLayeredFast, MultiLayeredFastConfig::default(), 1000, 1e-3);
