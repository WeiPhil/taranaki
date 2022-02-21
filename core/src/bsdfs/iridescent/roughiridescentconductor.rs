use crate::{
    base::{
        bitmap::DataFormat,
        configparsing::{
            variants::{
                array2f_or_float, from_microfacet_dist_type, texture_or_reflectance_spectrum,
            },
            Configurable, TnkiConfigId,
        },
        frame::Frame,
        microfacet::{MicrofacetDist, MicrofacetDistInterface, MicrofacetDistType},
        optics::{reflect_around, thin_film_conductor_reflectance},
        records::{BsdfLobe, BsdfRecord, ItsRecord, Measure},
        spectrum::{SpectralPdf, Spectrum, SpectrumType, Zero},
        vector::*,
        Float,
    },
    bsdfs::BsdfInterface,
    gen_struct_config,
    samplers::{Sampler, SamplerInterface},
    test_sample_and_pdf_consistent, test_sample_equal_eval_over_pdf,
    textures::{
        constantspectrum::SpectrumDisplayMode, ConstantSpectrumConfig, Texture, TextureConfig,
        TextureInterface,
    },
};

#[cfg(feature = "rgb")]
use crate::base::spectrum::SampledWavelengths;

use std::fmt::Debug;
#[derive(Debug, Clone)]
pub struct RoughIridescentConductor {
    /// External index of refraction
    eta_ext: Float,
    /// Index of refraction of the thin-film (real only)
    eta_film: Float,
    /// Thin-film thickness (in nanometer)
    film_thickness: Float,
    /// Index of refraction of the base layer (real part)
    eta_base: Texture,
    /// Index of refraction of the base layer (imaginary part)
    kappa_base: Texture,
    /// Microfacet distribution model used
    micro_dist: MicrofacetDist,
    /// A unique id in sync with the associated configuration
    config_id: TnkiConfigId,
}

gen_struct_config!(RoughIridescentConductorConfig for RoughIridescentConductor, {
    eta_ext: Float = 1.000277,
    eta_film: Float = 1.5046,
    film_thickness: Float = 400.0,
    #[serde(deserialize_with = "from_microfacet_dist_type")]
    distribution : MicrofacetDistType = MicrofacetDistType::Ggx,
    #[serde(deserialize_with = "array2f_or_float")]
    alpha: Vector2f = Vector2f::new(0.1,0.1),
    #[serde(deserialize_with = "texture_or_reflectance_spectrum")]
    eta_base: TextureConfig = ConstantSpectrumConfig::new(Color3f::repeat(1.0),SpectrumType::Reflectance, SpectrumDisplayMode::Raw).into(),
    #[serde(deserialize_with = "texture_or_reflectance_spectrum")]
    kappa_base: TextureConfig = ConstantSpectrumConfig::new(Color3f::repeat(0.5),SpectrumType::Reflectance, SpectrumDisplayMode::Raw).into(),
});

impl From<RoughIridescentConductorConfig> for RoughIridescentConductor {
    fn from(mut config: RoughIridescentConductorConfig) -> RoughIridescentConductor {
        let config_id = config.id();

        if cfg!(not(feature = "spectral")) {
            warn!("Iridescent materials are subject to spectral aliasing and should only be used in spectral mode.");
        }

        // We clamp the roughness to 1e-4 to avoid floating point issues
        let alpha = Vector2f::new(config.alpha.x.max(1e-4), config.alpha.y.max(1e-4));
        let micro_dist = MicrofacetDist::new(alpha.x, alpha.y, config.distribution);

        // Set the data format to reflectance data for both kappa and eta if not specified
        if let TextureConfig::BitmapTexture(config) = &mut config.eta_base {
            if let DataFormat::Auto = config.format {
                config.format = DataFormat::ReflectanceRgb;
            }
        }
        if let TextureConfig::BitmapTexture(config) = &mut config.kappa_base {
            if let DataFormat::Auto = config.format {
                config.format = DataFormat::ReflectanceRgb;
            }
        }

        RoughIridescentConductor {
            micro_dist,
            eta_ext: config.eta_ext,
            eta_film: config.eta_film,
            film_thickness: config.film_thickness,
            eta_base: config.eta_base.into(),
            kappa_base: config.kappa_base.into(),
            config_id,
        }
    }
}

impl BsdfInterface for RoughIridescentConductor {
    fn sample_and_pdf(
        &self,
        bsdf_rec: &mut BsdfRecord,
        sampler: &mut Sampler,
    ) -> (Spectrum, SpectralPdf) {
        // If the incident direction is not in the right hemisphere
        if Frame::cos_theta(&bsdf_rec.wi) <= 0.0 {
            return (Spectrum::zero(), SpectralPdf::zero());
        }

        // Sample the distribution of visible microfacet normal
        let m = self.micro_dist.sample(&bsdf_rec.wi, sampler.next_2d());

        // Avoids a rare case where the normal constructed had infinite slope
        if !m.x.is_finite() || !m.y.is_finite() {
            return (Spectrum::zero(), SpectralPdf::zero());
        }

        // Reflected incident direction about m
        let wo = reflect_around(&bsdf_rec.wi, &m);

        bsdf_rec.wo = Some(wo);
        bsdf_rec.sampled_lobe = BsdfLobe::GLOSSY_REFLECTION;
        bsdf_rec.eta = 1.0;
        if Frame::cos_theta(&wo) <= 0.0 {
            return (Spectrum::zero(), SpectralPdf::zero());
        }

        let g_wo = self.micro_dist.smith_g1(&wo, &m);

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

        let f_airy = thin_film_conductor_reflectance(
            self.eta_ext,
            self.eta_film,
            self.eta_base.eval(&bsdf_rec.its)[0],
            self.kappa_base.eval(&bsdf_rec.its)[0],
            self.film_thickness,
            bsdf_rec.wi.dot(&m),
            &sampled_wavelengths,
        );

        let d = self.micro_dist.eval(&m);

        if d == 0.0 {
            return (Spectrum::zero(), SpectralPdf::zero());
        }

        // PDF_visible / jacobian , jacobian = wi.dot(&m).abs()
        let g_wi = self.micro_dist.smith_g1(&bsdf_rec.wi, &m);
        let pdf = SpectralPdf::from(d * g_wi / (4.0 * Frame::cos_theta(&bsdf_rec.wi)));

        (f_airy * g_wo, pdf)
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

        let f_airy = thin_film_conductor_reflectance(
            self.eta_ext,
            self.eta_film,
            self.eta_base.eval(&bsdf_rec.its)[0],
            self.kappa_base.eval(&bsdf_rec.its)[0],
            self.film_thickness,
            bsdf_rec.wi.dot(&wh),
            &sampled_wavelengths,
        );

        // The cos_theta(wo) factor in the denominator cancels out because
        // we evalute eval * cos_theta(wo)
        f_airy * g * d / (4.0 * Frame::cos_theta(&bsdf_rec.wi))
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

    fn lobes(&self, _its: &ItsRecord) -> BsdfLobe {
        // TODO : add anisotropy based on roughness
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
            configparsing::ui::{update_on_drag_or_lost_focus, ConfigurableUi, UpdateWith},
            spectrum::SpectrumType,
        },
        scene::SceneEdit,
        textures::{constantspectrum::SpectrumDisplayMode, ConstantSpectrumConfig},
    };
    use std::collections::HashMap;

    impl UpdateWith<RoughIridescentConductorConfig> for RoughIridescentConductor {}

    impl ConfigurableUi for RoughIridescentConductorConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.horizontal(|ui| {
                if self.distribution.configurable_ui(ui, ctx, scene_edits) {
                    update_parent = true;
                }
            });
            ui.separator();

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

            ui.separator();

            ui.horizontal(|ui| {
                ui.label("eta exterior (constant spectrum)");
                update_on_drag_or_lost_focus(
                    ui.add(egui::DragValue::new(&mut self.eta_ext).speed(0.1)),
                    &mut update_parent,
                );
            });
            ui.separator();
            ui.horizontal(|ui| {
                ui.label("eta film(constant spectrum)");
                update_on_drag_or_lost_focus(
                    ui.add(egui::DragValue::new(&mut self.eta_film).speed(0.1)),
                    &mut update_parent,
                );
            });
            ui.horizontal(|ui| {
                ui.label("film thickness(constant spectrum)");
                update_on_drag_or_lost_focus(
                    ui.add(egui::DragValue::new(&mut self.film_thickness).speed(0.1)),
                    &mut update_parent,
                );
            });
            ui.separator();
            ui.horizontal(|ui| {
                ui.label("eta base(constant spectrum)");
                let eta_base_const = &mut match &mut self.eta_base {
                    TextureConfig::ConstantSpectrum(config) => config.rgb[0],
                    TextureConfig::CheckerboardTexture(_) => 0.0,
                    TextureConfig::BitmapTexture(_) => 0.0,
                };
                update_on_drag_or_lost_focus(
                    ui.add(egui::DragValue::new(eta_base_const).speed(0.1)),
                    &mut update_parent,
                );

                self.eta_base = ConstantSpectrumConfig::new(
                    Color3f::repeat(*eta_base_const),
                    SpectrumType::Reflectance,
                    SpectrumDisplayMode::Raw,
                )
                .into()
            });
            ui.horizontal(|ui| {
                ui.label("kappa base(constant spectrum)");
                let kappa_base_const = &mut match &mut self.kappa_base {
                    TextureConfig::ConstantSpectrum(config) => config.rgb[0],
                    TextureConfig::CheckerboardTexture(_) => 0.0,
                    TextureConfig::BitmapTexture(_) => 0.0,
                };
                update_on_drag_or_lost_focus(
                    ui.add(egui::DragValue::new(kappa_base_const).speed(0.1)),
                    &mut update_parent,
                );

                self.kappa_base = ConstantSpectrumConfig::new(
                    Color3f::repeat(*kappa_base_const),
                    SpectrumType::Reflectance,
                    SpectrumDisplayMode::Raw,
                )
                .into()
            });
            update_parent
        }
    }
}

test_sample_equal_eval_over_pdf!(
    RoughIridescentConductor,
    RoughIridescentConductorConfig::default(),
    1000,
    1e-5
);
test_sample_and_pdf_consistent!(
    RoughIridescentConductor,
    RoughIridescentConductorConfig::default(),
    100,
    1e-3
);
