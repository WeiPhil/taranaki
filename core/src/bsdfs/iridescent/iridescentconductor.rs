use crate::{
    base::records::{BsdfLobe, BsdfRecord, Measure},
    base::{
        bitmap::DataFormat,
        configparsing::{variants::texture_or_reflectance_spectrum, Configurable, TnkiConfigId},
        frame::Frame,
        optics::{reflect, thin_film_conductor_reflectance},
        spectrum::{rgb::RgbSpectrum, SpectralPdf, Spectrum, Zero},
        vector::Color3f,
        Float,
    },
    bsdfs::BsdfInterface,
    gen_struct_config,
    samplers::Sampler,
    test_sample_and_pdf_consistent, test_sample_equal_eval_over_pdf,
    textures::{Texture, TextureConfig, TextureInterface},
};

#[cfg(feature = "rgb")]
use crate::{
    base::spectrum::{SampledWavelengths, INV_SPECTRUM_SAMPLES},
    samplers::SamplerInterface,
};

use std::fmt::Debug;
#[derive(Debug, Clone)]
pub struct IridescentConductor {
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
    /// A unique id in sync with the associated configuration
    config_id: TnkiConfigId,
}

gen_struct_config!(IridescentConductorConfig for IridescentConductor, {
    eta_ext: Float where "default_eta_ext" = 1.000277,
    eta_film: Float where "default_eta_film" = 1.5046,
    film_thickness: Float where "default_film_thickness" = 400.0,
    #[serde(deserialize_with = "texture_or_reflectance_spectrum")]
    eta_base: TextureConfig where "default_eta_base" = TextureConfig::from(RgbSpectrum::Reflectance{ rgb : Color3f::repeat(1.0)}),
    #[serde(deserialize_with = "texture_or_reflectance_spectrum")]
    kappa_base: TextureConfig where "default_kappa_base" = TextureConfig::from(RgbSpectrum::Reflectance{ rgb : Color3f::repeat(0.5)}),
});

impl IridescentConductor {
    pub fn new(mut config: IridescentConductorConfig) -> IridescentConductor {
        let config_id = config.id();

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

        IridescentConductor {
            eta_ext: config.eta_ext,
            eta_film: config.eta_film,
            film_thickness: config.film_thickness,
            eta_base: config.eta_base.into(),
            kappa_base: config.kappa_base.into(),
            config_id,
        }
    }
}

impl BsdfInterface for IridescentConductor {
    #[allow(dead_code)]
    fn sample(&self, bsdf_rec: &mut BsdfRecord, sampler: &mut Sampler) -> Spectrum {
        // Check that we are on the correct side of the hemisphere
        if Frame::cos_theta(&bsdf_rec.wi) <= 0.0 {
            Spectrum::zero()
        } else {
            bsdf_rec.wo = Some(reflect(&bsdf_rec.wi));
            bsdf_rec.sampled_lobe = BsdfLobe::DIRAC_REFLECTION;
            bsdf_rec.eta = 1.0;
            bsdf_rec.measure = Measure::Dirac;

            let reflectance = {
                // For RGB we stochastically sample three wavelength for which we compute the
                #[cfg(feature = "rgb")]
                {
                    let (sampled_wavelengths, _, weight) =
                        &SampledWavelengths::sample_spectrum(sampler.next());

                    let sampled_reflectance = thin_film_conductor_reflectance(
                        self.eta_ext,
                        self.eta_film,
                        self.eta_base.eval(&bsdf_rec.its)[0],
                        self.kappa_base.eval(&bsdf_rec.its)[0],
                        self.film_thickness,
                        Frame::cos_theta(&bsdf_rec.its.wi),
                        sampled_wavelengths,
                    );
                    Spectrum::from_rgb(
                        &(sampled_reflectance * weight * INV_SPECTRUM_SAMPLES)
                            .to_rgb_at_sampled_wavelengths(sampled_wavelengths),
                    )
                }
                // Otherwise we use the incoming wavelength at the intersection
                #[cfg(feature = "spectral")]
                {
                    thin_film_conductor_reflectance(
                        self.eta_ext,
                        self.eta_film,
                        self.eta_base.eval(&bsdf_rec.its)[0],
                        self.kappa_base.eval(&bsdf_rec.its)[0],
                        self.film_thickness,
                        Frame::cos_theta(&bsdf_rec.its.wi),
                        &bsdf_rec.its.wavelengths,
                    )
                }
            };

            reflectance
        }
    }

    fn eval(&self, bsdf_rec: &BsdfRecord) -> Spectrum {
        let wo = &bsdf_rec
            .wo
            .expect("Cannot evaluate the record for an unkown outgoing direction");

        // The evaluation can only be non-zero if we explicitely requested for the discrete measure
        if bsdf_rec.measure != Measure::Dirac
            || Frame::cos_theta(&bsdf_rec.wi) <= 0.0
            || Frame::cos_theta(wo) <= 0.0
            || (reflect(&bsdf_rec.wi).dot(wo) - 1.0).abs() > 1e-3
        {
            Spectrum::zero()
        } else {
            let reflectance = {
                // For RGB we stochastically sample three wavelength for which we compute the
                #[cfg(feature = "rgb")]
                {
                    use rand::thread_rng;
                    use rand::Rng;
                    let (sampled_wavelengths, _, weight) =
                        &SampledWavelengths::sample_spectrum(thread_rng().gen::<Float>());

                    let sampled_reflectance = thin_film_conductor_reflectance(
                        self.eta_ext,
                        self.eta_film,
                        self.eta_base.eval(&bsdf_rec.its)[0],
                        self.kappa_base.eval(&bsdf_rec.its)[0],
                        self.film_thickness,
                        Frame::cos_theta(&bsdf_rec.its.wi),
                        sampled_wavelengths,
                    );
                    Spectrum::from_rgb(
                        &(sampled_reflectance * weight * INV_SPECTRUM_SAMPLES)
                            .to_rgb_at_sampled_wavelengths(sampled_wavelengths),
                    )
                }
                // Otherwise we use the incoming wavelength at the intersection
                #[cfg(feature = "spectral")]
                {
                    thin_film_conductor_reflectance(
                        self.eta_ext,
                        self.eta_film,
                        self.eta_base.eval(&bsdf_rec.its)[0],
                        self.kappa_base.eval(&bsdf_rec.its)[0],
                        self.film_thickness,
                        Frame::cos_theta(&bsdf_rec.its.wi),
                        &bsdf_rec.its.wavelengths,
                    )
                }
            };

            reflectance
        }
    }

    fn pdf(&self, bsdf_rec: &BsdfRecord) -> SpectralPdf {
        let wo = &bsdf_rec
            .wo
            .expect("Cannot evaluate the record for an unkown outgoing direction");

        // The pdf can only be non-zero if we explicitely requested for the discrete measure
        if bsdf_rec.measure != Measure::Dirac
            || Frame::cos_theta(&bsdf_rec.wi) <= 0.0
            || Frame::cos_theta(wo) <= 0.0
            || (reflect(&bsdf_rec.wi).dot(wo) - 1.0).abs() > 1e-3
        {
            SpectralPdf::zero()
        } else {
            SpectralPdf::from(1.0)
        }
    }

    fn sample_and_pdf(
        &self,
        bsdf_rec: &mut BsdfRecord,
        sampler: &mut Sampler,
    ) -> (Spectrum, SpectralPdf) {
        // Check that we are on the correct side of the hemisphere
        if Frame::cos_theta(&bsdf_rec.wi) <= 0.0 {
            (Spectrum::zero(), SpectralPdf::zero())
        } else {
            bsdf_rec.wo = Some(reflect(&bsdf_rec.wi));
            bsdf_rec.sampled_lobe = BsdfLobe::DIRAC_REFLECTION;
            bsdf_rec.eta = 1.0;
            bsdf_rec.measure = Measure::Dirac;

            let reflectance = {
                // For RGB we stochastically sample three wavelength for which we compute the
                #[cfg(feature = "rgb")]
                {
                    let (sampled_wavelengths, _, weight) =
                        &SampledWavelengths::sample_spectrum(sampler.next());

                    let sampled_reflectance = thin_film_conductor_reflectance(
                        self.eta_ext,
                        self.eta_film,
                        self.eta_base.eval(&bsdf_rec.its)[0],
                        self.kappa_base.eval(&bsdf_rec.its)[0],
                        self.film_thickness,
                        Frame::cos_theta(&bsdf_rec.its.wi),
                        sampled_wavelengths,
                    );
                    Spectrum::from_rgb(
                        &(sampled_reflectance * weight * INV_SPECTRUM_SAMPLES)
                            .to_rgb_at_sampled_wavelengths(sampled_wavelengths),
                    )
                }
                // Otherwise we use the incoming wavelength at the intersection
                #[cfg(feature = "spectral")]
                {
                    thin_film_conductor_reflectance(
                        self.eta_ext,
                        self.eta_film,
                        self.eta_base.eval(&bsdf_rec.its)[0],
                        self.kappa_base.eval(&bsdf_rec.its)[0],
                        self.film_thickness,
                        Frame::cos_theta(&bsdf_rec.its.wi),
                        &bsdf_rec.its.wavelengths,
                    )
                }
            };

            (reflectance, SpectralPdf::from(1.0))
        }
    }

    fn lobes(&self) -> BsdfLobe {
        BsdfLobe::DIRAC_REFLECTION | BsdfLobe::FRONT_SIDE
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

    impl ConfigurableUi for IridescentConductorConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::CtxRef,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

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
            update_parent
        }
    }
}

test_sample_equal_eval_over_pdf!(
    IridescentConductor,
    IridescentConductorConfig::default(),
    1000
);
test_sample_and_pdf_consistent!(
    IridescentConductor,
    IridescentConductorConfig::default(),
    1000
);
