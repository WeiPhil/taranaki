use crate::{
    base::records::{BsdfLobe, BsdfRecord, Measure},
    base::{
        configparsing::{Configurable, TnkiConfigId},
        frame::Frame,
        optics::{reflect, refract, thin_film_dielectric_reflectance},
        spectrum::{SpectralPdf, Spectrum, Zero},
        Float,
    },
    bsdfs::BsdfInterface,
    gen_struct_config,
    samplers::{Sampler, SamplerInterface},
    test_sample_and_pdf_consistent, test_sample_equal_eval_over_pdf,
};

#[cfg(feature = "rgb")]
use crate::base::spectrum::SampledWavelengths;

use std::fmt::Debug;
#[derive(Debug, Clone)]
pub struct IridescentDielectric {
    /// External index of refraction
    eta_ext: Float,
    /// Index of refraction of the thin-film (real only)
    eta_film: Float,
    /// Thin-film thickness (in nanometer)
    film_thickness: Float,
    /// Index of refraction of the base layer (real only)
    eta_base: Float,
    /// A unique id in sync with the associated configuration
    config_id: TnkiConfigId,
}

gen_struct_config!(IridescentDielectricConfig for IridescentDielectric, {
    eta_ext: Float where "default_eta_ext" = 1.000277,
    eta_film: Float where "default_eta_film" = 1.5046,
    film_thickness: Float where "default_film_thickness" = 400.0,
    eta_base: Float where "default_eta_base" = 1.000277,
});

impl IridescentDielectric {
    pub fn new(config: IridescentDielectricConfig) -> IridescentDielectric {
        let config_id = config.id();

        if cfg!(not(feature = "spectral")) {
            warn!("Iridescent materials are subject to spectral aliasing and should only be used in spectral mode.");
        }

        IridescentDielectric {
            eta_ext: config.eta_ext,
            eta_film: config.eta_film,
            film_thickness: config.film_thickness,
            eta_base: config.eta_base,
            config_id,
        }
    }
}

impl BsdfInterface for IridescentDielectric {
    fn sample(&self, bsdf_rec: &mut BsdfRecord, sampler: &mut Sampler) -> Spectrum {
        let cos_theta_i = Frame::cos_theta(&bsdf_rec.its.wi);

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

        let (reflectance, cos_theta_t) = thin_film_dielectric_reflectance(
            self.eta_ext,
            self.eta_film,
            self.eta_base,
            self.film_thickness,
            cos_theta_i,
            sampled_wavelengths,
        );

        if sampler.next() <= reflectance.mean() {
            // sampling a reflection
            bsdf_rec.wo = Some(reflect(&bsdf_rec.wi));
            bsdf_rec.sampled_lobe = BsdfLobe::DIRAC_REFLECTION;
            bsdf_rec.eta = 1.0;
            bsdf_rec.measure = Measure::Dirac;

            Spectrum::from(reflectance / reflectance.mean())
        } else {
            // sampling a refraction
            bsdf_rec.wo = Some(refract(
                &bsdf_rec.wi,
                cos_theta_t,
                self.eta_base / self.eta_ext,
                self.eta_ext / self.eta_base,
            ));
            bsdf_rec.sampled_lobe = BsdfLobe::DIRAC_TRANSMISSION;
            bsdf_rec.measure = Measure::Dirac;

            /*
             *  When a transmission occurs we need to rescale the radiance to take into
             *  account the solid angle compression. This usually cancels out along a path
             *  but can lead to small errors in certain setups.
             */
            let compression;
            if cos_theta_t < 0.0 {
                bsdf_rec.eta = self.eta_base / self.eta_ext;
                compression = self.eta_ext / self.eta_base;
            } else {
                bsdf_rec.eta = self.eta_ext / self.eta_base;
                compression = self.eta_base / self.eta_ext;
            };

            compression * compression * (Spectrum::from(1.0) - reflectance)
                / (1.0 - reflectance.mean())
        }
    }

    fn eval(&self, bsdf_rec: &BsdfRecord) -> Spectrum {
        let wo = &bsdf_rec
            .wo
            .expect("Cannot evaluate the record for an unkown outgoing direction");

        // The evaluation can only be non-zero if we explicitely requested for the discrete measure
        if bsdf_rec.measure != Measure::Dirac {
            return Spectrum::zero();
        }
        // Compute the fresnel
        let cos_theta_i = Frame::cos_theta(&bsdf_rec.its.wi);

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

        let (reflectance, cos_theta_t) = thin_film_dielectric_reflectance(
            self.eta_ext,
            self.eta_film,
            self.eta_base,
            self.film_thickness,
            cos_theta_i,
            sampled_wavelengths,
        );

        // We evaluate the reflection/refraction based on which hemisphere both directions are
        if Frame::cos_theta(&bsdf_rec.wi) * Frame::cos_theta(wo) >= 0.0 {
            if (reflect(&bsdf_rec.wi).dot(wo) - 1.0).abs() > 1e-3 {
                return Spectrum::zero();
            }
            Spectrum::from(reflectance)
        } else {
            let refracted = refract(
                &bsdf_rec.wi,
                cos_theta_t,
                self.eta_base / self.eta_ext,
                self.eta_ext / self.eta_base,
            );

            if (refracted.dot(wo) - 1.0).abs() > 1e-3 {
                return Spectrum::zero();
            }
            /*
             *  When a transmission occurs we need to rescale the radiance to take into
             *  account the solid angle compression. This usually cancels out along a path
             *  but can lead to small errors in certain setups.
             *  TODO: only apply the compression for radiance, i.e. not for importance when light tracing
             */
            let compression;
            if cos_theta_t < 0.0 {
                compression = self.eta_ext / self.eta_base;
            } else {
                compression = self.eta_base / self.eta_ext;
            };

            (Spectrum::from(1.0) - reflectance) * compression * compression
        }
    }

    fn pdf(&self, bsdf_rec: &BsdfRecord) -> SpectralPdf {
        let wo = &bsdf_rec
            .wo
            .expect("Cannot evaluate the record for an unkown outgoing direction");

        // The pdf can only be non-zero if we explicitely requested for the discrete measure
        if bsdf_rec.measure != Measure::Dirac {
            return SpectralPdf::zero();
        }
        // Compute the fresnel
        let cos_theta_i = Frame::cos_theta(&bsdf_rec.its.wi);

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

        let (reflectance, cos_theta_t) = thin_film_dielectric_reflectance(
            self.eta_ext,
            self.eta_film,
            self.eta_base,
            self.film_thickness,
            cos_theta_i,
            sampled_wavelengths,
        );

        // We evaluate the reflection/refraction based on which hemisphere both directions are
        if Frame::cos_theta(&bsdf_rec.wi) * Frame::cos_theta(wo) >= 0.0 {
            if (reflect(&bsdf_rec.wi).dot(wo) - 1.0).abs() > 1e-3 {
                return SpectralPdf::zero();
            }
            SpectralPdf::from(reflectance.mean())
        } else {
            let refracted = refract(
                &bsdf_rec.wi,
                cos_theta_t,
                self.eta_base / self.eta_ext,
                self.eta_ext / self.eta_base,
            );
            if (refracted.dot(wo) - 1.0).abs() > 1e-3 {
                return SpectralPdf::zero();
            }
            SpectralPdf::from(1.0 - reflectance.mean())
        }
    }

    fn sample_and_pdf(
        &self,
        bsdf_rec: &mut BsdfRecord,
        sampler: &mut Sampler,
    ) -> (Spectrum, SpectralPdf) {
        let cos_theta_i = Frame::cos_theta(&bsdf_rec.its.wi);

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

        let (reflectance, cos_theta_t) = thin_film_dielectric_reflectance(
            self.eta_ext,
            self.eta_film,
            self.eta_base,
            self.film_thickness,
            cos_theta_i,
            sampled_wavelengths,
        );

        if sampler.next() <= reflectance.mean() {
            // sampling a reflection
            bsdf_rec.wo = Some(reflect(&bsdf_rec.wi));
            bsdf_rec.sampled_lobe = BsdfLobe::DIRAC_REFLECTION;
            bsdf_rec.eta = 1.0;
            bsdf_rec.measure = Measure::Dirac;
            (
                Spectrum::from(reflectance / reflectance.mean()),
                SpectralPdf::from(reflectance.mean()),
            )
        } else {
            // sampling a refraction
            bsdf_rec.wo = Some(refract(
                &bsdf_rec.wi,
                cos_theta_t,
                self.eta_base / self.eta_ext,
                self.eta_ext / self.eta_base,
            ));
            bsdf_rec.sampled_lobe = BsdfLobe::DIRAC_TRANSMISSION;
            bsdf_rec.measure = Measure::Dirac;

            /*
             *  When a transmission occurs we need to rescale the radiance to take into
             *  account the solid angle compression. This usually cancels out along a path
             *  but can lead to small errors in certain setups.
             */
            let compression;
            if cos_theta_t < 0.0 {
                bsdf_rec.eta = self.eta_base / self.eta_ext;
                compression = self.eta_ext / self.eta_base;
            } else {
                bsdf_rec.eta = self.eta_ext / self.eta_base;
                compression = self.eta_base / self.eta_ext;
            };

            (
                compression * compression * (Spectrum::from(1.0) - reflectance)
                    / (1.0 - reflectance.mean()),
                SpectralPdf::from(1.0 - reflectance.mean()),
            )
        }
    }

    fn lobes(&self) -> BsdfLobe {
        BsdfLobe::DIRAC | BsdfLobe::FRONT_SIDE | BsdfLobe::BACK_SIDE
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

    impl ConfigurableUi for IridescentDielectricConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::CtxRef,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label("eta exterior");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.eta_ext)
                                .speed(0.1)
                                .clamp_range(0.0..=Float::MAX),
                        ),
                        &mut update_parent,
                    );
                });
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label("eta film");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.eta_film)
                                .speed(0.1)
                                .clamp_range(0.0..=Float::MAX),
                        ),
                        &mut update_parent,
                    );
                });
                ui.horizontal(|ui| {
                    ui.label("film thickness");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.film_thickness)
                                .speed(0.1)
                                .clamp_range(0.0..=Float::MAX),
                        ),
                        &mut update_parent,
                    );
                });
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label("eta base");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.eta_base)
                                .speed(0.1)
                                .clamp_range(0.0..=Float::MAX),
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
    IridescentDielectric,
    IridescentDielectricConfig::default(),
    1000
);
test_sample_and_pdf_consistent!(
    IridescentDielectric,
    IridescentDielectricConfig::default(),
    1000
);
