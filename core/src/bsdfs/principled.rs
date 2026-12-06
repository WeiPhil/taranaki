use super::BsdfInterface;
use crate::{
    base::{
        bitmap::DataFormat,
        configparsing::{
            variants::texture_or_reflectance_spectrum, Configurable, TnkiConfigId,
        },
        frame::Frame,
        microfacet::{GgxDistribution, MicrofacetDistInterface},
        optics::{fresnel, reflect_around, refract_around},
        records::{BsdfLobe, BsdfRecord, ItsRecord, Measure},
        spectrum::{SpectralPdf, Spectrum, SpectrumType, Zero},
        vector::*,
        warp, Float, ScalarFloat, EPSILON, INV_PI, PI,
    },
    gen_struct_config,
    samplers::{Sampler, SamplerInterface},
    test_sample_and_pdf_consistent, test_sample_equal_eval_over_pdf,
    textures::{
        constantspectrum::SpectrumDisplayMode, ConstantSpectrumConfig, Texture, TextureConfig,
        TextureInterface,
    },
};
use std::fmt::Debug;

#[inline]
fn schlick_weight(cos_theta: Float) -> Float {
    let m = (1.0 - cos_theta).clamp(0.0, 1.0);
    let m2 = m * m;
    m2 * m2 * m
}

#[inline]
fn gtr1_eval(cos_theta_h: Float, alpha: Float) -> Float {
    if cos_theta_h <= 0.0 {
        return 0.0;
    }
    let a2 = alpha * alpha;
    if (a2 - 1.0).abs() < EPSILON {
        return INV_PI;
    }
    let t = 1.0 + (a2 - 1.0) * cos_theta_h * cos_theta_h;
    (a2 - 1.0) / (PI * a2.ln() * t)
}

#[inline]
fn gtr1_sample(sample: Vector2f, alpha: Float) -> Normal3f {
    let a2 = alpha * alpha;
    let cos_theta_sqr = if (a2 - 1.0).abs() < EPSILON {
        1.0 - sample.x
    } else {
        ((1.0 - a2.powf(1.0 - sample.x)) / (1.0 - a2)).clamp(0.0, 1.0)
    };
    let cos_theta = cos_theta_sqr.sqrt();
    let sin_theta = (1.0 - cos_theta_sqr).max(0.0).sqrt();
    let (sin_phi, cos_phi) = (2.0 * PI * sample.y).sin_cos();
    Normal3f::new(sin_theta * cos_phi, sin_theta * sin_phi, cos_theta)
}

#[inline]
fn smith_g1_ggx_iso(w: &Vector3f, m: &Vector3f, alpha: Float) -> Float {
    if m.dot(w) * Frame::cos_theta(w) <= 0.0 {
        return 0.0;
    }
    let abs_tan_theta = Frame::tan_theta(w).abs();
    if abs_tan_theta == 0.0 {
        return 1.0;
    }
    let root = alpha * abs_tan_theta;
    2.0 / (1.0 + Float::from(1.0).hypot(root))
}

#[derive(Clone)]
pub struct Principled {
    base_color: Texture,
    roughness: Texture,
    anisotropic: Float,
    aspect: Float,
    metallic: Texture,
    spec_trans: Float,
    eta: Float,
    inv_eta: Float,
    spec_tint: Float,
    sheen: Float,
    sheen_tint: Float,
    flatness: Float,
    clearcoat: Float,
    clearcoat_gloss: Float,
    clearcoat_alpha: Float,
    config_id: TnkiConfigId,
}

struct PrincipledSampleParams {
    roughness: Float,
    metallic: Float,
    micro_dist: GgxDistribution,
    prob_diffuse: Float,
    prob_ggx: Float,
    prob_clearcoat: Float,
}

gen_struct_config!(PrincipledConfig for Principled, {
    #[serde(alias = "albedo", deserialize_with = "texture_or_reflectance_spectrum")]
    base_color: TextureConfig = ConstantSpectrumConfig::default().into(),
    #[serde(deserialize_with = "texture_or_reflectance_spectrum")]
    roughness: TextureConfig = ConstantSpectrumConfig::new(
        Color3f::repeat(0.5 as ScalarFloat),
        SpectrumType::Reflectance,
        SpectrumDisplayMode::Raw,
    ).into(),
    anisotropic: Float = Float::from(0.0),
    #[serde(deserialize_with = "texture_or_reflectance_spectrum")]
    metallic: TextureConfig = ConstantSpectrumConfig::new(
        Color3f::repeat(0.0 as ScalarFloat),
        SpectrumType::Reflectance,
        SpectrumDisplayMode::Raw,
    ).into(),
    #[serde(alias = "specular_transmission")]
    spec_trans: Float = Float::from(0.0),
    #[serde(alias = "ior", alias = "int_ior")]
    eta: Float = Float::from(1.5),
    #[serde(alias = "specular_tint")]
    spec_tint: Float = Float::from(0.0),
    sheen: Float = Float::from(0.0),
    sheen_tint: Float = Float::from(0.0),
    flatness: Float = Float::from(0.0),
    clearcoat: Float = Float::from(0.0),
    clearcoat_gloss: Float = Float::from(1.0),
});

impl Principled {
    fn compute_params(mut config: PrincipledConfig) -> Self {
        let config_id = config.id();

        if let TextureConfig::BitmapTexture(tex_cfg) = &mut config.base_color {
            if let DataFormat::Auto = tex_cfg.format {
                tex_cfg.format = DataFormat::ReflectanceRgb;
            }
        }
        if let TextureConfig::BitmapTexture(tex_cfg) = &mut config.roughness {
            if let DataFormat::Auto = tex_cfg.format {
                tex_cfg.format = DataFormat::Raw3;
            }
        }
        if let TextureConfig::BitmapTexture(tex_cfg) = &mut config.metallic {
            if let DataFormat::Auto = tex_cfg.format {
                tex_cfg.format = DataFormat::Raw3;
            }
        }

        let base_color = Texture::from(config.base_color);
        let roughness = Texture::from(config.roughness);
        let anisotropic = config.anisotropic.clamp(0.0, 1.0);
        let aspect = (1.0 - 0.9 * anisotropic).sqrt();
        let metallic = Texture::from(config.metallic);
        let spec_trans = config.spec_trans.clamp(0.0, 1.0);
        let eta = config.eta.max(1.0001);
        let inv_eta = 1.0 / eta;
        let spec_tint = config.spec_tint.clamp(0.0, 1.0);
        let sheen = config.sheen.clamp(0.0, 1.0);
        let sheen_tint = config.sheen_tint.clamp(0.0, 1.0);
        let flatness = config.flatness.clamp(0.0, 1.0);
        let clearcoat = config.clearcoat.clamp(0.0, 1.0);
        let clearcoat_gloss = config.clearcoat_gloss.clamp(0.0, 1.0);

        // Clearcoat GTR1 roughness mapped from clearcoat_gloss in [0, 1] -> [0.1, 0.001]
        let clearcoat_alpha = (1.0 - clearcoat_gloss) * 0.1 + clearcoat_gloss * 0.001;

        Principled {
            base_color,
            roughness,
            anisotropic,
            aspect,
            metallic,
            spec_trans,
            eta,
            inv_eta,
            spec_tint,
            sheen,
            sheen_tint,
            flatness,
            clearcoat,
            clearcoat_gloss,
            clearcoat_alpha,
            config_id,
        }
    }

    #[inline]
    fn eval_sample_params(&self, its: &ItsRecord) -> PrincipledSampleParams {
        // Supports scalar constants, grayscale textures, and packed ORM/ARM textures (G=roughness, B=metallic)
        let roughness = self.roughness.eval_float3(&its.uv).y.clamp(0.0, 1.0);
        let metallic = self.metallic.eval_float3(&its.uv).z.clamp(0.0, 1.0);
        let r2 = roughness * roughness;
        let alpha_min = 0.001;
        let alpha_x = (r2 / self.aspect).max(alpha_min);
        let alpha_y = (r2 * self.aspect).max(alpha_min);
        let micro_dist = GgxDistribution::new(alpha_x, alpha_y);

        let w_diff = (1.0 - metallic) * (1.0 - self.spec_trans);
        let w_ggx = 1.0;
        let w_cc = 0.25 * self.clearcoat;
        let w_sum = w_diff + w_ggx + w_cc;

        let (prob_diffuse, prob_ggx, prob_clearcoat) = if w_sum > 0.0 {
            (w_diff / w_sum, w_ggx / w_sum, w_cc / w_sum)
        } else {
            (0.0, 1.0, 0.0)
        };

        PrincipledSampleParams {
            roughness,
            metallic,
            micro_dist,
            prob_diffuse,
            prob_ggx,
            prob_clearcoat,
        }
    }

    #[inline]
    fn tint_spectrum(c: &Spectrum) -> Spectrum {
        let lum = c.mean();
        if lum > EPSILON {
            c / lum
        } else {
            Spectrum::from(1.0)
        }
    }

    #[inline]
    fn refl_prob(&self, metallic: Float, f_diel: Float) -> Float {
        let trans_weight = (1.0 - metallic) * self.spec_trans * (1.0 - f_diel);
        (1.0 - trans_weight).clamp(0.0, 1.0)
    }
}

impl From<PrincipledConfig> for Principled {
    fn from(config: PrincipledConfig) -> Principled {
        Self::compute_params(config)
    }
}

impl BsdfInterface for Principled {
    fn sample_and_pdf(
        &self,
        bsdf_rec: &mut BsdfRecord,
        sampler: &mut Sampler,
    ) -> (Spectrum, SpectralPdf) {
        let cos_theta_i = Frame::cos_theta(&bsdf_rec.wi);
        if cos_theta_i == 0.0 {
            return (Spectrum::zero(), SpectralPdf::zero());
        }

        let params = self.eval_sample_params(bsdf_rec.its);
        let flip_opaque = cos_theta_i < 0.0 && self.spec_trans <= 0.0;
        let wi_eff = if flip_opaque {
            Vector3f::new(bsdf_rec.wi.x, bsdf_rec.wi.y, -bsdf_rec.wi.z)
        } else {
            bsdf_rec.wi
        };

        // Back-face hit: only dielectric transmission/internal reflection if spec_trans > 0
        if cos_theta_i < 0.0 && !flip_opaque {
            if params.metallic >= 1.0 {
                return (Spectrum::zero(), SpectralPdf::zero());
            }
            let wi_flipped = -bsdf_rec.wi;
            let m = params.micro_dist.sample(&wi_flipped, sampler.next_2d());
            if !m.x.is_finite() || !m.y.is_finite() || Frame::cos_theta(&m) <= 0.0 {
                return (Spectrum::zero(), SpectralPdf::zero());
            }
            let (f, cos_theta_t) = fresnel(bsdf_rec.wi.dot(&m), self.eta, self.inv_eta);
            if sampler.next() < f {
                let wo = reflect_around(&bsdf_rec.wi, &m);
                if Frame::cos_theta(&wo) >= 0.0 {
                    return (Spectrum::zero(), SpectralPdf::zero());
                }
                bsdf_rec.wo = Some(wo);
                bsdf_rec.eta = 1.0;
                bsdf_rec.sampled_lobe = BsdfLobe::GLOSSY_REFLECTION;
            } else {
                let wo = refract_around(&bsdf_rec.wi, &m, cos_theta_t, self.eta, self.inv_eta);
                if Frame::cos_theta(&wo) <= 0.0 {
                    return (Spectrum::zero(), SpectralPdf::zero());
                }
                bsdf_rec.wo = Some(wo);
                bsdf_rec.eta = self.eta;
                bsdf_rec.sampled_lobe = BsdfLobe::GLOSSY_TRANSMISSION;
            }

            let pdf = self.pdf(bsdf_rec);
            return if pdf.is_zero() {
                (Spectrum::zero(), SpectralPdf::zero())
            } else {
                (self.eval(bsdf_rec) / pdf, pdf)
            };
        }

        // Front-face hit (or two-sided opaque back-face hit)
        let mut sample = sampler.next_2d();
        let u = sample.x;
        let mut wo_out;

        if u < params.prob_diffuse {
            // 1. Sample diffuse + sheen hemisphere
            sample.x = u / params.prob_diffuse;
            wo_out = warp::square_to_cosine_hemisphere(sample);
            if Frame::cos_theta(&wo_out) <= 0.0 {
                return (Spectrum::zero(), SpectralPdf::zero());
            }
            bsdf_rec.eta = 1.0;
            bsdf_rec.sampled_lobe = BsdfLobe::DIFFUSE_REFLECTION;
        } else if u < params.prob_diffuse + params.prob_ggx {
            // 2. Sample main GGX microfacet distribution
            sample.x = (u - params.prob_diffuse) / params.prob_ggx;
            let m = params.micro_dist.sample(&wi_eff, sample);
            if !m.x.is_finite() || !m.y.is_finite() || Frame::cos_theta(&m) <= 0.0 {
                return (Spectrum::zero(), SpectralPdf::zero());
            }
            let (f_diel, cos_theta_t) = fresnel(wi_eff.dot(&m), self.eta, self.inv_eta);
            let p_refl = self.refl_prob(params.metallic, f_diel);

            if p_refl >= 1.0 || sampler.next() < p_refl {
                wo_out = reflect_around(&wi_eff, &m);
                if Frame::cos_theta(&wo_out) <= 0.0 {
                    return (Spectrum::zero(), SpectralPdf::zero());
                }
                bsdf_rec.eta = 1.0;
                bsdf_rec.sampled_lobe = BsdfLobe::GLOSSY_REFLECTION;
            } else {
                wo_out = refract_around(&wi_eff, &m, cos_theta_t, self.eta, self.inv_eta);
                if Frame::cos_theta(&wo_out) >= 0.0 {
                    return (Spectrum::zero(), SpectralPdf::zero());
                }
                bsdf_rec.eta = self.inv_eta;
                bsdf_rec.sampled_lobe = BsdfLobe::GLOSSY_TRANSMISSION;
            }
        } else {
            // 3. Sample clearcoat GTR1 distribution
            sample.x = (u - (params.prob_diffuse + params.prob_ggx)) / params.prob_clearcoat;
            let m = gtr1_sample(sample, self.clearcoat_alpha);
            wo_out = reflect_around(&wi_eff, &m);
            if Frame::cos_theta(&wo_out) <= 0.0 {
                return (Spectrum::zero(), SpectralPdf::zero());
            }
            bsdf_rec.eta = 1.0;
            bsdf_rec.sampled_lobe = BsdfLobe::GLOSSY_REFLECTION;
        }

        if flip_opaque {
            wo_out.z = -wo_out.z;
        }
        bsdf_rec.wo = Some(wo_out);

        let pdf = self.pdf(bsdf_rec);
        if pdf.is_zero() {
            (Spectrum::zero(), SpectralPdf::zero())
        } else {
            (self.eval(bsdf_rec) / pdf, pdf)
        }
    }

    fn eval(&self, bsdf_rec: &BsdfRecord) -> Spectrum {
        let Some(wo) = bsdf_rec.wo.as_ref() else {
            return Spectrum::zero();
        };
        if bsdf_rec.measure != Measure::SolidAngle {
            return Spectrum::zero();
        }

        let mut cos_theta_i = Frame::cos_theta(&bsdf_rec.wi);
        let mut cos_theta_o = Frame::cos_theta(wo);
        if cos_theta_i == 0.0 || cos_theta_o == 0.0 {
            return Spectrum::zero();
        }

        let params = self.eval_sample_params(bsdf_rec.its);
        let c0 = self.base_color.eval(bsdf_rec.its);
        let reflect = cos_theta_i * cos_theta_o > 0.0;
        let flip_opaque = cos_theta_i < 0.0 && self.spec_trans <= 0.0;

        // Back-face or transmission interactions
        if (cos_theta_i < 0.0 && !flip_opaque) || !reflect {
            if self.spec_trans <= 0.0 || params.metallic >= 1.0 {
                return Spectrum::zero();
            }

            let rel_eta = if cos_theta_i > 0.0 {
                self.eta
            } else {
                self.inv_eta
            };

            let mut m = if reflect {
                (bsdf_rec.wi + wo).normalize()
            } else {
                (bsdf_rec.wi + wo * rel_eta).normalize()
            };
            if Frame::cos_theta(&m) < 0.0 {
                m = -m;
            }

            if bsdf_rec.wi.dot(&m) * cos_theta_i <= 0.0 || wo.dot(&m) * cos_theta_o <= 0.0 {
                return Spectrum::zero();
            }

            let d = params.micro_dist.eval(&m);
            if d == 0.0 {
                return Spectrum::zero();
            }
            let g = params.micro_dist.shadow_masking(&bsdf_rec.wi, wo, &m);
            let (f_diel, _) = fresnel(bsdf_rec.wi.dot(&m), self.eta, self.inv_eta);
            let trans_scale = (1.0 - params.metallic) * self.spec_trans;

            if reflect {
                // Internal dielectric reflection
                let val = trans_scale * f_diel * d * g / (4.0 * cos_theta_i.abs());
                return c0 * val;
            } else {
                // Dielectric rough transmission
                let wi_dot_m = bsdf_rec.wi.dot(&m);
                let wo_dot_m = wo.dot(&m);
                let sqrt_denom = wi_dot_m + rel_eta * wo_dot_m;
                if sqrt_denom.abs() < EPSILON {
                    return Spectrum::zero();
                }
                let factor = (((1.0 - f_diel) * d * g * wi_dot_m * wo_dot_m)
                    / (cos_theta_i * sqrt_denom * sqrt_denom))
                    .abs();
                return c0.sqrt() * (trans_scale * factor);
            }
        }

        let (wi_eff, wo_eff) = if flip_opaque {
            cos_theta_i = -cos_theta_i;
            cos_theta_o = -cos_theta_o;
            (
                Vector3f::new(bsdf_rec.wi.x, bsdf_rec.wi.y, -bsdf_rec.wi.z),
                Vector3f::new(wo.x, wo.y, -wo.z),
            )
        } else {
            (bsdf_rec.wi, *wo)
        };

        // Front-side reflection (cos_theta_i > 0 && cos_theta_o > 0)
        let wh = (wi_eff + wo_eff).normalize();
        let cos_theta_d = wo_eff.dot(&wh);
        let c_tint = Self::tint_spectrum(&c0);

        let mut result = Spectrum::zero();
        let diff_weight = (1.0 - params.metallic) * (1.0 - self.spec_trans);

        // 1. Disney Diffuse + Retro-Reflection + Flatness (Fake Subsurface)
        if diff_weight > 0.0 {
            let fo = schlick_weight(cos_theta_o);
            let fi = schlick_weight(cos_theta_i);

            let fd90 = 0.5 + 2.0 * params.roughness * cos_theta_d * cos_theta_d;
            let f_burley = (1.0 + (fd90 - 1.0) * fi) * (1.0 + (fd90 - 1.0) * fo);

            let f_diff = if self.flatness > 0.0 {
                let fss90 = params.roughness * cos_theta_d * cos_theta_d;
                let fss = (1.0 + (fss90 - 1.0) * fi) * (1.0 + (fss90 - 1.0) * fo);
                let f_ss = 1.25 * (fss * (1.0 / (cos_theta_i + cos_theta_o) - 0.5) + 0.5);
                (1.0 - self.flatness) * f_burley + self.flatness * f_ss
            } else {
                f_burley
            };

            result += c0 * (diff_weight * INV_PI * f_diff * cos_theta_o);

            // 2. Disney Sheen
            if self.sheen > 0.0 {
                let c_sheen =
                    Spectrum::from(1.0 - self.sheen_tint) + c_tint * self.sheen_tint;
                let fd = schlick_weight(cos_theta_d.abs());
                result += c_sheen * (diff_weight * self.sheen * fd * cos_theta_o);
            }
        }

        // 3. Main Anisotropic GGX Specular Reflection
        let d = params.micro_dist.eval(&wh);
        if d > 0.0 {
            let g = params.micro_dist.shadow_masking(&wi_eff, &wo_eff, &wh);
            let (f_diel, _) = fresnel(wi_eff.dot(&wh), self.eta, self.inv_eta);
            let ks_tint = Spectrum::from(1.0 - self.spec_tint) + c_tint * self.spec_tint;
            let f_metal =
                c0.clone() + (Spectrum::from(1.0) - c0) * schlick_weight(cos_theta_d.abs());
            let f_spec =
                ks_tint * ((1.0 - params.metallic) * f_diel) + f_metal * params.metallic;
            result += f_spec * (d * g / (4.0 * cos_theta_i));
        }

        // 4. Clearcoat GTR1 Specular Lobe
        if self.clearcoat > 0.0 {
            let dc = gtr1_eval(Frame::cos_theta(&wh), self.clearcoat_alpha);
            if dc > 0.0 {
                let fc = 0.04 + 0.96 * schlick_weight(cos_theta_d.abs());
                let gc = smith_g1_ggx_iso(&wi_eff, &wh, 0.25)
                    * smith_g1_ggx_iso(&wo_eff, &wh, 0.25);
                result += Spectrum::from(0.25 * self.clearcoat * fc * dc * gc / (4.0 * cos_theta_i));
            }
        }

        result
    }

    fn pdf(&self, bsdf_rec: &BsdfRecord) -> SpectralPdf {
        let Some(wo) = bsdf_rec.wo.as_ref() else {
            return SpectralPdf::zero();
        };
        if bsdf_rec.measure != Measure::SolidAngle {
            return SpectralPdf::zero();
        }

        let mut cos_theta_i = Frame::cos_theta(&bsdf_rec.wi);
        let cos_theta_o = Frame::cos_theta(wo);
        if cos_theta_i == 0.0 || cos_theta_o == 0.0 {
            return SpectralPdf::zero();
        }

        let params = self.eval_sample_params(bsdf_rec.its);
        let reflect = cos_theta_i * cos_theta_o > 0.0;
        let flip_opaque = cos_theta_i < 0.0 && self.spec_trans <= 0.0;

        // Back-face or transmission
        if (cos_theta_i < 0.0 && !flip_opaque) || !reflect {
            if self.spec_trans <= 0.0 || params.metallic >= 1.0 {
                return SpectralPdf::zero();
            }

            let rel_eta = if cos_theta_i > 0.0 {
                self.eta
            } else {
                self.inv_eta
            };

            let mut m = if reflect {
                (bsdf_rec.wi + wo).normalize()
            } else {
                (bsdf_rec.wi + wo * rel_eta).normalize()
            };
            if Frame::cos_theta(&m) < 0.0 {
                m = -m;
            }

            if bsdf_rec.wi.dot(&m) * cos_theta_i <= 0.0 || wo.dot(&m) * cos_theta_o <= 0.0 {
                return SpectralPdf::zero();
            }

            let wi_upper = if cos_theta_i > 0.0 {
                bsdf_rec.wi
            } else {
                -bsdf_rec.wi
            };
            let d = params.micro_dist.eval(&m);
            if d == 0.0 {
                return SpectralPdf::zero();
            }
            let g1 = params.micro_dist.smith_g1(&wi_upper, &m);
            let (f_diel, _) = fresnel(bsdf_rec.wi.dot(&m), self.eta, self.inv_eta);

            if reflect {
                // Back-face internal reflection (cos_theta_i < 0 && cos_theta_o < 0)
                let pdf_val = f_diel * d * g1 / (4.0 * cos_theta_i.abs());
                return SpectralPdf::from(pdf_val);
            } else {
                let wi_dot_m = bsdf_rec.wi.dot(&m);
                let wo_dot_m = wo.dot(&m);
                let sqrt_denom = wi_dot_m + rel_eta * wo_dot_m;
                if sqrt_denom.abs() < EPSILON {
                    return SpectralPdf::zero();
                }
                let dwh_dwo =
                    (rel_eta * rel_eta * wo_dot_m.abs()) / (sqrt_denom * sqrt_denom);
                let vndf_pdf = d * g1 * wi_dot_m.abs() / cos_theta_i.abs();

                let trans_prob = if cos_theta_i > 0.0 {
                    params.prob_ggx * (1.0 - self.refl_prob(params.metallic, f_diel))
                } else {
                    1.0 - f_diel
                };
                return SpectralPdf::from(trans_prob * vndf_pdf * dwh_dwo);
            }
        }

        let (wi_eff, wo_eff) = if flip_opaque {
            cos_theta_i = -cos_theta_i;
            (
                Vector3f::new(bsdf_rec.wi.x, bsdf_rec.wi.y, -bsdf_rec.wi.z),
                Vector3f::new(wo.x, wo.y, -wo.z),
            )
        } else {
            (bsdf_rec.wi, *wo)
        };

        // Front-side reflection (cos_theta_i > 0 && cos_theta_o > 0)
        let wh = (wi_eff + wo_eff).normalize();
        let cos_theta_h = Frame::cos_theta(&wh);
        if cos_theta_h <= 0.0 {
            return SpectralPdf::zero();
        }

        let mut total_pdf = 0.0;

        // 1. Diffuse cosine hemisphere PDF
        if params.prob_diffuse > 0.0 {
            total_pdf += params.prob_diffuse * warp::square_to_cosine_hemisphere_pdf(&wo_eff);
        }

        // 2. Main GGX VNDF reflection PDF
        if params.prob_ggx > 0.0 {
            let d = params.micro_dist.eval(&wh);
            if d > 0.0 {
                let g1 = params.micro_dist.smith_g1(&wi_eff, &wh);
                let (f_diel, _) = fresnel(wi_eff.dot(&wh), self.eta, self.inv_eta);
                let p_refl = self.refl_prob(params.metallic, f_diel);
                total_pdf += params.prob_ggx * p_refl * d * g1 / (4.0 * cos_theta_i);
            }
        }

        // 3. Clearcoat GTR1 reflection PDF
        if params.prob_clearcoat > 0.0 {
            let dc = gtr1_eval(cos_theta_h, self.clearcoat_alpha);
            let wo_dot_wh = wo_eff.dot(&wh).abs();
            if dc > 0.0 && wo_dot_wh > EPSILON {
                total_pdf += params.prob_clearcoat * dc * cos_theta_h / (4.0 * wo_dot_wh);
            }
        }

        SpectralPdf::from(total_pdf)
    }

    fn lobes(&self, _its: &ItsRecord) -> BsdfLobe {
        let mut lobes = BsdfLobe::GLOSSY_REFLECTION
            | BsdfLobe::DIFFUSE_REFLECTION
            | BsdfLobe::FRONT_SIDE
            | BsdfLobe::BACK_SIDE;
        if self.spec_trans > 0.0 {
            lobes |= BsdfLobe::GLOSSY_TRANSMISSION;
        }
        if self.anisotropic > 0.0 {
            lobes |= BsdfLobe::ANISOTROPIC;
        }
        lobes
    }

    fn config_id(&self) -> TnkiConfigId {
        self.config_id
    }
}

impl Debug for Principled {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        fmt.debug_struct("Principled")
            .field("base_color", &self.base_color)
            .field("roughness", &self.roughness)
            .field("anisotropic", &self.anisotropic)
            .field("metallic", &self.metallic)
            .field("spec_trans", &self.spec_trans)
            .field("eta", &self.eta)
            .field("spec_tint", &self.spec_tint)
            .field("sheen", &self.sheen)
            .field("sheen_tint", &self.sheen_tint)
            .field("flatness", &self.flatness)
            .field("clearcoat", &self.clearcoat)
            .field("clearcoat_gloss", &self.clearcoat_gloss)
            .field("config_id", &self.config_id)
            .finish()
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

    impl UpdateWith<PrincipledConfig> for Principled {
        fn update_with(&mut self, config: PrincipledConfig) {
            if self.config_id != config.id() {
                debug!("Updating Principled from a configurable with a distinct id!");
            }
            *self = Principled::compute_params(config);
        }
    }

    impl ConfigurableUi for PrincipledConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::Context,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.vertical(|ui| {
                egui::CollapsingHeader::new("base_color")
                    .id_source(format!("base_color_{:?}", self.id()))
                    .default_open(true)
                    .show(ui, |ui| {
                        if self.base_color.configurable_ui(ui, ctx, scene_edits) {
                            update_parent = true;
                        }
                    });

                egui::CollapsingHeader::new("roughness")
                    .id_source(format!("roughness_{:?}", self.id()))
                    .default_open(true)
                    .show(ui, |ui| {
                        if self.roughness.configurable_ui(ui, ctx, scene_edits) {
                            update_parent = true;
                        }
                    });

                egui::CollapsingHeader::new("metallic")
                    .id_source(format!("metallic_{:?}", self.id()))
                    .default_open(true)
                    .show(ui, |ui| {
                        if self.metallic.configurable_ui(ui, ctx, scene_edits) {
                            update_parent = true;
                        }
                    });

                let mut slider = |ui: &mut egui::Ui, label: &str, val: &mut ScalarFloat, range: std::ops::RangeInclusive<ScalarFloat>| {
                    ui.horizontal(|ui| {
                        ui.label(label);
                        update_on_drag_or_lost_focus(
                            ui.add(egui::Slider::new(val, range)),
                            &mut update_parent,
                        );
                    });
                };

                slider(ui, "anisotropic", &mut self.anisotropic, 0.0..=1.0);
                slider(ui, "spec_tint", &mut self.spec_tint, 0.0..=1.0);
                slider(ui, "spec_trans", &mut self.spec_trans, 0.0..=1.0);
                slider(ui, "eta (IOR)", &mut self.eta, 1.001..=3.0);
                slider(ui, "sheen", &mut self.sheen, 0.0..=1.0);
                slider(ui, "sheen_tint", &mut self.sheen_tint, 0.0..=1.0);
                slider(ui, "flatness", &mut self.flatness, 0.0..=1.0);
                slider(ui, "clearcoat", &mut self.clearcoat, 0.0..=1.0);
                slider(ui, "clearcoat_gloss", &mut self.clearcoat_gloss, 0.0..=1.0);
            });

            update_parent
        }
    }
}

test_sample_equal_eval_over_pdf!(Principled, PrincipledConfig::default(), 1000, 1e-5);
test_sample_and_pdf_consistent!(Principled, PrincipledConfig::default(), 1000, 1e-4);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::base::spectrum::SpectrumType;
    use crate::base::vector::Color3f;
    use crate::textures::constantspectrum::SpectrumDisplayMode;

    fn full_principled_config() -> PrincipledConfig {
        let mut cfg = PrincipledConfig::default();
        cfg.base_color = ConstantSpectrumConfig::new(
            Color3f::new(0.8, 0.3, 0.2),
            SpectrumType::Reflectance,
            SpectrumDisplayMode::Wheel,
        )
        .into();
        cfg.roughness = ConstantSpectrumConfig::new(
            Color3f::repeat(0.3),
            SpectrumType::Reflectance,
            SpectrumDisplayMode::Raw,
        )
        .into();
        cfg.anisotropic = 0.5;
        cfg.metallic = ConstantSpectrumConfig::new(
            Color3f::repeat(0.35),
            SpectrumType::Reflectance,
            SpectrumDisplayMode::Raw,
        )
        .into();
        cfg.spec_trans = 0.25;
        cfg.eta = 1.5;
        cfg.spec_tint = 0.5;
        cfg.sheen = 0.4;
        cfg.sheen_tint = 0.6;
        cfg.flatness = 0.35;
        cfg.clearcoat = 0.8;
        cfg.clearcoat_gloss = 0.9;
        cfg
    }

    mod all_lobes {
        use super::*;
        test_sample_equal_eval_over_pdf!(Principled, full_principled_config(), 1000, 1e-4);
        test_sample_and_pdf_consistent!(Principled, full_principled_config(), 1000, 1e-4);
    }
}
