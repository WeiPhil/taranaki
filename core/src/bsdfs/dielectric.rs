use super::BsdfInterface;
use crate::base::configparsing::Configurable;
use crate::base::configparsing::TnkiConfigId;
use crate::base::spectrum::SpectralPdf;
use crate::gen_struct_config;
use crate::samplers::SamplerInterface;
use crate::test_sample_and_pdf_consistent;
use crate::test_sample_equal_eval_over_pdf;
use crate::{
    base::{
        frame::Frame,
        optics::*,
        records::{BsdfLobe, BsdfRecord, Measure},
        spectrum::{Spectrum, Zero},
        Float,
    },
    samplers::Sampler,
};
use std::fmt::Debug;

#[derive(Debug, Clone)]
pub struct Dielectric {
    /// The relative index of refraction
    eta: Float,
    /// Inverse of the relative index of refraction
    inv_eta: Float,
    /// A unique id in sync with the associated configuration
    config_id: TnkiConfigId,
}

gen_struct_config!(DielectricConfig for Dielectric, {
    // Extorior medium index of refraction, default = air
    ext_ior : Float where "default_ext_ior" = 1.000277 ,
    // Interior medium index of refraction, default = BK7 borosilicate optical glass
    int_ior : Float where "default_int_ior" = 1.5046 ,
});

impl Dielectric {
    pub fn new(config: DielectricConfig) -> Dielectric {
        let eta = config.int_ior / config.ext_ior;

        Dielectric {
            eta,
            inv_eta: 1.0 / eta,
            config_id: config.id(),
        }
    }
}

impl BsdfInterface for Dielectric {
    fn sample(&self, bsdf_rec: &mut BsdfRecord, sampler: &mut Sampler) -> Spectrum {
        // Compute the fresnel to know if we should sample a reflection or a refraction
        let (cos_theta_t, fresnel) =
            fresnel(Frame::cos_theta(&bsdf_rec.wi), self.eta, self.inv_eta);

        if sampler.next() <= fresnel {
            // Reflected direction with respect to the halfvector m
            bsdf_rec.wo = Some(reflect(&bsdf_rec.wi));
            bsdf_rec.sampled_lobe = BsdfLobe::DIRAC_REFLECTION;
            bsdf_rec.eta = 1.0;
            bsdf_rec.measure = Measure::Dirac;
            Spectrum::from(1.0)
        } else {
            // Refracted direction with respect to the halfvector m
            bsdf_rec.wo = Some(refract(&bsdf_rec.wi, cos_theta_t, self.eta, self.inv_eta));
            bsdf_rec.sampled_lobe = BsdfLobe::DIRAC_TRANSMISSION;
            bsdf_rec.measure = Measure::Dirac;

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

            Spectrum::from(compression * compression)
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
        let (cos_theta_t, fresnel) =
            fresnel(Frame::cos_theta(&bsdf_rec.wi), self.eta, self.inv_eta);

        // We evaluate the reflection/refraction based on which hemisphere both directions are
        if Frame::cos_theta(&bsdf_rec.wi) * Frame::cos_theta(wo) >= 0.0 {
            if (reflect(&bsdf_rec.wi).dot(wo) - 1.0).abs() > 1e-3 {
                return Spectrum::zero();
            }
            Spectrum::from(fresnel)
        } else {
            if (refract(&bsdf_rec.wi, cos_theta_t, self.eta, self.inv_eta).dot(wo) - 1.0).abs()
                > 1e-3
            {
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
                compression = self.inv_eta;
            } else {
                compression = self.eta;
            };

            Spectrum::from((1.0 - fresnel) * compression * compression)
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
        let (cos_theta_t, fresnel) =
            fresnel(Frame::cos_theta(&bsdf_rec.wi), self.eta, self.inv_eta);

        // We evaluate the reflection/refraction based on which hemisphere both directions are
        if Frame::cos_theta(&bsdf_rec.wi) * Frame::cos_theta(wo) >= 0.0 {
            if (reflect(&bsdf_rec.wi).dot(wo) - 1.0).abs() > 1e-3 {
                return SpectralPdf::zero();
            }
            SpectralPdf::from(fresnel)
        } else {
            if (refract(&bsdf_rec.wi, cos_theta_t, self.eta, self.inv_eta).dot(wo) - 1.0).abs()
                > 1e-3
            {
                return SpectralPdf::zero();
            }
            SpectralPdf::from(1.0 - fresnel)
        }
    }

    fn sample_and_pdf(
        &self,
        bsdf_rec: &mut BsdfRecord,
        sampler: &mut Sampler,
    ) -> (Spectrum, SpectralPdf) {
        // Compute the fresnel to know if we should sample a reflection or a refraction
        let (cos_theta_t, fresnel) =
            fresnel(Frame::cos_theta(&bsdf_rec.wi), self.eta, self.inv_eta);

        if sampler.next() <= fresnel {
            // sampling a reflection

            bsdf_rec.wo = Some(reflect(&bsdf_rec.wi));
            bsdf_rec.sampled_lobe = BsdfLobe::DIRAC_REFLECTION;
            bsdf_rec.eta = 1.0;
            bsdf_rec.measure = Measure::Dirac;
            (Spectrum::from(1.0), SpectralPdf::from(fresnel))
        } else {
            // sampling a refraction

            bsdf_rec.wo = Some(refract(&bsdf_rec.wi, cos_theta_t, self.eta, self.inv_eta));
            bsdf_rec.sampled_lobe = BsdfLobe::DIRAC_TRANSMISSION;
            bsdf_rec.measure = Measure::Dirac;

            /*
             *  When a transmission occurs we need to rescale the radiance to take into
             *  account the solid angle compression. This usually cancels out along a path
             *  but can lead to small errors in certain setups.
             */
            let compression;
            if cos_theta_t < 0.0 {
                bsdf_rec.eta = self.eta;
                compression = self.inv_eta;
            } else {
                bsdf_rec.eta = self.inv_eta;
                compression = self.eta;
            };

            (
                Spectrum::from(compression * compression),
                SpectralPdf::from(1.0 - fresnel),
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

    impl ConfigurableUi for DielectricConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::CtxRef,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.vertical_centered_justified(|ui| {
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
            });
            update_parent
        }
    }
}

test_sample_equal_eval_over_pdf!(Dielectric, DielectricConfig::default(), 1000);
test_sample_and_pdf_consistent!(Dielectric, DielectricConfig::default(), 1000);
