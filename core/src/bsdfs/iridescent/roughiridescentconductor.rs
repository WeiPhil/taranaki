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
        optics::{reflect_around, thin_film_conductor_reflectance},
        spectrum::{rgb::RgbSpectrum, SpectralPdf, Spectrum, Zero},
        vector::*,
        Float,
    },
    bsdfs::BsdfInterface,
    gen_struct_config,
    samplers::{Sampler, SamplerInterface},
    test_sample_and_pdf_consistent, test_sample_equal_eval_over_pdf,
    textures::{Texture, TextureConfig, TextureInterface},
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
    micro_dist: MicrofacetDistribution,
    /// A unique id in sync with the associated configuration
    config_id: TnkiConfigId,
}

gen_struct_config!(RoughIridescentConductorConfig for RoughIridescentConductor, {
    eta_ext: Float where "default_eta_ext" = 1.0,
    eta_film: Float where "default_eta_film" = 1.0,
    film_thickness: Float where "default_film_thickness" = 400.0,
    distribution : String where "default_distribution" = String::from("ggx"),
    #[serde(deserialize_with = "array2f_or_float")]
    alpha: Vector2f where "default_alpha" = Vector2f::new(0.1,0.1),
    #[serde(deserialize_with = "texture_or_reflectance_spectrum")]
    eta_base: TextureConfig where "default_eta_base" = TextureConfig::from(RgbSpectrum::Reflectance{ rgb : Color3f::zeros()}),
    #[serde(deserialize_with = "texture_or_reflectance_spectrum")]
    kappa_base: TextureConfig where "default_kappa_base" = TextureConfig::from(RgbSpectrum::Reflectance{ rgb : Color3f::repeat(1.0)}),
});

impl RoughIridescentConductor {
    pub fn new(mut config: RoughIridescentConductorConfig) -> RoughIridescentConductor {
        let config_id = config.id();
        // We clamp the roughness to 1e-4 to avoid floating point issues
        let alpha = Vector2f::new(config.alpha.x.max(1e-4), config.alpha.y.max(1e-4));
        let micro_dist = match config.distribution.as_ref() {
            "ggx" => GgxDistribution::new(alpha.x, alpha.y).into(),
            "beckmann" => BeckmannDistribtion::new(alpha.x, alpha.y).into(),
            _ => {
                panic!("distribution: expects 'ggx' or 'beckmann'")
            }
        };

        // Set the data format to reflectance data for both kappa and eta if not specified
        if let TextureConfig::Bitmap(config) = &mut config.eta_base {
            if let DataFormat::Auto = config.format {
                config.format = DataFormat::ReflectanceRgb;
            }
        }
        if let TextureConfig::Bitmap(config) = &mut config.kappa_base {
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

        // eval / pdf
        f_airy * g_wo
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

    fn lobes(&self) -> BsdfLobe {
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
        base::configparsing::ui::{update_on_drag_or_lost_focus, ConfigurableUi},
        scene::SceneEdit,
    };
    use std::collections::HashMap;

    impl ConfigurableUi for RoughIridescentConductorConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::CtxRef,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.vertical(|ui| {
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
                    use crate::textures::constant::ConstantConfig;
                    let eta_base_const = &mut match &mut self.eta_base {
                        TextureConfig::Constant(ConstantConfig { value, .. }) => match value {
                            RgbSpectrum::Reflectance { rgb } => rgb[0],
                            RgbSpectrum::Illuminant { rgb } => rgb[0],
                        },
                        TextureConfig::Checkerboard(_) => 0.0,
                        TextureConfig::Bitmap(_) => 0.0,
                    };

                    update_on_drag_or_lost_focus(
                        ui.add(egui::DragValue::new(eta_base_const).speed(0.1)),
                        &mut update_parent,
                    );
                    self.eta_base = TextureConfig::from(RgbSpectrum::Reflectance {
                        rgb: Color3f::repeat(*eta_base_const),
                    })
                });
                ui.horizontal(|ui| {
                    ui.label("kappa base(constant spectrum)");
                    use crate::textures::constant::ConstantConfig;
                    let kappa_base_const = &mut match &mut self.kappa_base {
                        TextureConfig::Constant(ConstantConfig { value, .. }) => match value {
                            RgbSpectrum::Reflectance { rgb } => rgb[0],
                            RgbSpectrum::Illuminant { rgb } => rgb[0],
                        },
                        TextureConfig::Checkerboard(_) => 0.0,
                        TextureConfig::Bitmap(_) => 0.0,
                    };
                    update_on_drag_or_lost_focus(
                        ui.add(egui::DragValue::new(kappa_base_const).speed(0.1)),
                        &mut update_parent,
                    );

                    self.kappa_base = TextureConfig::from(RgbSpectrum::Reflectance {
                        rgb: Color3f::repeat(*kappa_base_const),
                    })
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
