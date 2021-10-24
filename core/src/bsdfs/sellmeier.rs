use super::BsdfInterface;
use crate::{
    base::{
        configparsing::{Configurable, TnkiConfigId},
        frame::Frame,
        optics::*,
        records::{BsdfLobe, BsdfRecord, ItsRecord, Measure},
        spectrum::{SpectralPdf, Spectrum, Zero},
        vector::*,
        Float,
    },
    samplers::{Sampler, SamplerInterface},
    test_sample_and_pdf_consistent, test_sample_equal_eval_over_pdf,
};

use crate::gen_struct_config;
use crate::measured::{from_optional_material, sellmeier::SellmeierCoeffs, Material};
use std::fmt::Debug;

#[derive(Debug, Clone)]
pub struct Sellmeier {
    /// The relative index of refraction
    coeffs: SellmeierCoeffs,
    // Extorior medium index of refraction, default = air
    ext_ior: Float,
    /// A unique id in sync with the associated configuration
    config_id: TnkiConfigId,
}

// TODO: why not randomly sample a wavelength rather than choosing the first one?
// TODO: implement a rough sellmeier BSDF
// TODO rewrite to directly deserialize from b,c, or material!

gen_struct_config!(SellmeierConfig for Sellmeier, {
    #[serde(deserialize_with="from_optional_material")]
    material : Option<Material> where "default_material" = Some(Material::Bk7),
    b: Option<Vector3f> where "default_b" = None,
    c: Option<Vector3f> where "default_c" = None,
    ext_ior : Float where "default_ext_ior" = 1.000277 ,
});

impl Sellmeier {
    pub fn new(config: SellmeierConfig) -> Sellmeier {
        if cfg!(not(feature = "spectral")) {
            warn!("The Sellmeier's bsdf is wavelength dependent and not suited for non-spectral rendering, a fixed wavelength of 587.6nm will be used (equivalent Bk7 dielectric material)");
        }

        // Either use the coefficients or the specified material, defaults to
        if let (Some(b), Some(c)) = (config.b, config.c) {
            Sellmeier {
                coeffs: SellmeierCoeffs { b, c },
                ext_ior: config.ext_ior,
                config_id: config.id(),
            }
        } else if let Some(material) = config.material {
            if config.b.is_some() || config.c.is_some() {
                panic!("A material name was parsed, coefficients b and c should not be specified!");
            } else {
                Sellmeier {
                    coeffs: SellmeierCoeffs::from(material),
                    ext_ior: config.ext_ior,
                    config_id: config.id(),
                }
            }
        } else {
            panic!("No material was parsed, coefficients b and c have to be specified instead!");
        }
    }

    #[allow(unused_variables)]
    fn sellmeier_ior(&self, its: &ItsRecord) -> Float {
        let lambda;
        #[cfg(feature = "spectral")]
        {
            // Use the first sampled wavelength and convert to micrometers
            lambda = its.wavelengths[0] * 0.001;
        }
        #[cfg(feature = "rgb")]
        {
            // For rgb render we choose an arbitrary wavelength
            // For the Bk7 material this will be equivalent to a dielectric with the same material
            lambda = 0.5876;
        };

        let lambda_sqr = lambda * lambda;

        let mut sellmeier = 1.0;
        for (b, c) in self.coeffs.b.iter().zip(self.coeffs.c.iter()) {
            sellmeier += (b * lambda_sqr) / (lambda_sqr - c);
        }

        sellmeier.sqrt()
    }
}

impl BsdfInterface for Sellmeier {
    fn sample(&self, bsdf_rec: &mut BsdfRecord, sampler: &mut Sampler) -> Spectrum {
        // Compute the wavelength dependent ior
        let int_ior = self.sellmeier_ior(bsdf_rec.its);
        let eta = int_ior / self.ext_ior;
        let inv_eta = self.ext_ior / int_ior;

        // Compute the fresnel to know if we should sample a reflection or a refraction
        let (cos_theta_t, fresnel) = fresnel(Frame::cos_theta(&bsdf_rec.wi), eta, inv_eta);

        if sampler.next() <= fresnel {
            // sampling a reflection

            bsdf_rec.wo = Some(reflect(&bsdf_rec.wi));
            bsdf_rec.sampled_lobe = BsdfLobe::DIRAC_REFLECTION;
            bsdf_rec.eta = 1.0;
            bsdf_rec.measure = Measure::Dirac;

            // Only the first wavelength is non-zero in the spectral case
            #[cfg(feature = "spectral")]
            {
                Spectrum::first(1.0)
            }
            #[cfg(feature = "rgb")]
            {
                Spectrum::from(1.0)
            }
        } else {
            // sampling a refraction

            bsdf_rec.wo = Some(refract(&bsdf_rec.wi, cos_theta_t, eta, inv_eta));
            bsdf_rec.sampled_lobe = BsdfLobe::DIRAC_TRANSMISSION;
            bsdf_rec.measure = Measure::Dirac;

            /*
             *  When a transmission occurs we need to rescale the radiance to take into
             *  account the solid angle compression. This usually cancels out along a path
             *  but can lead to small errors in certain setups.
             */
            let compression;
            if cos_theta_t < 0.0 {
                bsdf_rec.eta = eta;
                compression = inv_eta;
            } else {
                bsdf_rec.eta = inv_eta;
                compression = eta;
            };

            // Only the first wavelength is non-zero in the spectral case
            #[cfg(feature = "spectral")]
            {
                Spectrum::first(compression * compression)
            }
            #[cfg(feature = "rgb")]
            {
                Spectrum::from(compression * compression)
            }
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
        // Compute the wavelength dependent ior
        let int_ior = self.sellmeier_ior(bsdf_rec.its);
        let eta = int_ior / self.ext_ior;
        let inv_eta = self.ext_ior / int_ior;

        // Compute the fresnel
        let (cos_theta_t, fresnel) = fresnel(Frame::cos_theta(&bsdf_rec.wi), eta, inv_eta);

        // We evaluate the reflection/refraction based on which hemisphere both directions are
        if Frame::cos_theta(&bsdf_rec.wi) * Frame::cos_theta(wo) >= 0.0 {
            if (reflect(&bsdf_rec.wi).dot(wo) - 1.0).abs() > 1e-3 {
                return Spectrum::zero();
            }
            // Only the first wavelength is non-zero in the spectral case
            #[cfg(feature = "spectral")]
            {
                Spectrum::first(fresnel)
            }
            #[cfg(feature = "rgb")]
            {
                Spectrum::from(fresnel)
            }
        } else {
            if (refract(&bsdf_rec.wi, cos_theta_t, eta, inv_eta).dot(wo) - 1.0).abs() > 1e-3 {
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
                compression = inv_eta;
            } else {
                compression = eta;
            };

            // Only the first wavelength is non-zero in the spectral case
            #[cfg(feature = "spectral")]
            {
                Spectrum::first((1.0 - fresnel) * compression * compression)
            }
            #[cfg(feature = "rgb")]
            {
                Spectrum::from((1.0 - fresnel) * compression * compression)
            }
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

        // Compute the wavelength dependent ior
        let int_ior = self.sellmeier_ior(bsdf_rec.its);
        let eta = int_ior / self.ext_ior;
        let inv_eta = self.ext_ior / int_ior;

        // Compute the fresnel
        let (cos_theta_t, fresnel) = fresnel(Frame::cos_theta(&bsdf_rec.wi), eta, inv_eta);

        // We evaluate the reflection/refraction based on which hemisphere both directions are
        if Frame::cos_theta(&bsdf_rec.wi) * Frame::cos_theta(wo) >= 0.0 {
            if (reflect(&bsdf_rec.wi).dot(wo) - 1.0).abs() > 1e-3 {
                return SpectralPdf::zero();
            }
            // Only the first wavelength is non-zero in the spectral case
            #[cfg(feature = "spectral")]
            {
                SpectralPdf::first(fresnel)
            }
            #[cfg(feature = "rgb")]
            {
                SpectralPdf::from(fresnel)
            }
        } else {
            if (refract(&bsdf_rec.wi, cos_theta_t, eta, inv_eta).dot(wo) - 1.0).abs() > 1e-3 {
                return SpectralPdf::zero();
            }
            // Only the first wavelength is non-zero in the spectral case
            #[cfg(feature = "spectral")]
            {
                SpectralPdf::first(1.0 - fresnel)
            }
            #[cfg(feature = "rgb")]
            {
                SpectralPdf::from(1.0 - fresnel)
            }
        }
    }

    fn sample_and_pdf(
        &self,
        bsdf_rec: &mut BsdfRecord,
        sampler: &mut Sampler,
    ) -> (Spectrum, SpectralPdf) {
        // Compute the wavelength dependent ior
        let int_ior = self.sellmeier_ior(bsdf_rec.its);
        let eta = int_ior / self.ext_ior;
        let inv_eta = self.ext_ior / int_ior;

        // Compute the fresnel to know if we should sample a reflection or a refraction
        let (cos_theta_t, fresnel) = fresnel(Frame::cos_theta(&bsdf_rec.wi), eta, inv_eta);

        if sampler.next() <= fresnel {
            // sampling a reflection

            bsdf_rec.wo = Some(reflect(&bsdf_rec.wi));
            bsdf_rec.sampled_lobe = BsdfLobe::DIRAC_REFLECTION;
            bsdf_rec.eta = 1.0;
            bsdf_rec.measure = Measure::Dirac;

            // Only the first wavelength is non-zero in the spectral case
            #[cfg(feature = "spectral")]
            {
                (Spectrum::first(1.0), SpectralPdf::first(fresnel))
            }
            #[cfg(feature = "rgb")]
            {
                (Spectrum::from(1.0), SpectralPdf::from(fresnel))
            }
        } else {
            // sampling a refraction

            bsdf_rec.wo = Some(refract(&bsdf_rec.wi, cos_theta_t, eta, inv_eta));
            bsdf_rec.sampled_lobe = BsdfLobe::DIRAC_TRANSMISSION;
            bsdf_rec.measure = Measure::Dirac;

            /*
             *  When a transmission occurs we need to rescale the radiance to take into
             *  account the solid angle compression. This usually cancels out along a path
             *  but can lead to small errors in certain setups.
             */
            let compression;
            if cos_theta_t < 0.0 {
                bsdf_rec.eta = eta;
                compression = inv_eta;
            } else {
                bsdf_rec.eta = inv_eta;
                compression = eta;
            };

            // Only the first wavelength is non-zero in the spectral case
            #[cfg(feature = "spectral")]
            {
                (
                    Spectrum::first(compression * compression),
                    SpectralPdf::first(1.0 - fresnel),
                )
            }
            #[cfg(feature = "rgb")]
            {
                (
                    Spectrum::from(compression * compression),
                    SpectralPdf::from(1.0 - fresnel),
                )
            }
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
    use crate::measured::{MATERIALS, MATERIALS_STR};
    use crate::{
        base::configparsing::ui::{update_on_drag_or_lost_focus, ConfigurableUi},
        scene::SceneEdit,
    };
    use std::collections::HashMap;

    impl ConfigurableUi for SellmeierConfig {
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

                let mut use_measured_material = self.material.is_some();

                ui.separator();
                ui.horizontal(|ui| {
                    if ui
                        .checkbox(&mut use_measured_material, "Use measured material")
                        .changed()
                    {
                        if use_measured_material {
                            self.material = Some(Material::Bk7);
                            self.b = None;
                            self.c = None;
                        } else {
                            // Default to BK7
                            self.material = None;
                            self.b = Some(Vector3f::new(1.03961212, 0.231792344, 1.01046945));
                            self.c = Some(Vector3f::new(0.00600069867, 0.0200179144, 103.560653));
                        }
                        update_parent = true;
                    }
                });

                if let Some(initial_material) = self.material.as_ref() {
                    let mut changed_material = initial_material.clone();

                    ui.horizontal(|ui| {
                        ui.label("Measured Material");
                        egui::ComboBox::from_id_source("measured_material_combobox")
                            .selected_text(format!("{:?}", initial_material))
                            .width(130.0)
                            .show_ui(ui, |ui| {
                                for (&material, material_str) in MATERIALS
                                    .iter()
                                    .zip(MATERIALS_STR)
                                    .filter(|(mat, _)| mat.has_sellmeier_coeffs())
                                {
                                    ui.selectable_value(
                                        &mut changed_material,
                                        material,
                                        material_str,
                                    );
                                }
                            });
                    });

                    if changed_material != *initial_material {
                        self.material = Some(changed_material);
                        update_parent = true;
                    }
                }

                if let (Some(b), Some(c)) = (&mut self.b, &mut self.c) {
                    let config_id = self.id;
                    ui.vertical(|ui| {
                        ui.label("Sellmeier Coefficients");
                        ui.indent(format!("sellmeier_coeffs{:?}", config_id), |ui| {
                            ui.horizontal(|ui| {
                                ui.label("b :");
                                update_on_drag_or_lost_focus(
                                    ui.add(
                                        egui::DragValue::new(&mut b[0])
                                            .speed(0.0005)
                                            .clamp_range(0.0..=Float::MAX),
                                    ),
                                    &mut update_parent,
                                );
                                update_on_drag_or_lost_focus(
                                    ui.add(
                                        egui::DragValue::new(&mut b[1])
                                            .speed(0.0005)
                                            .clamp_range(0.0..=Float::MAX),
                                    ),
                                    &mut update_parent,
                                );
                                update_on_drag_or_lost_focus(
                                    ui.add(
                                        egui::DragValue::new(&mut b[2])
                                            .speed(0.0005)
                                            .clamp_range(0.0..=Float::MAX),
                                    ),
                                    &mut update_parent,
                                );
                            });
                            ui.horizontal(|ui| {
                                ui.label("c :");
                                update_on_drag_or_lost_focus(
                                    ui.add(
                                        egui::DragValue::new(&mut c[0])
                                            .speed(0.0005)
                                            .clamp_range(0.0..=Float::MAX),
                                    ),
                                    &mut update_parent,
                                );
                                update_on_drag_or_lost_focus(
                                    ui.add(
                                        egui::DragValue::new(&mut c[1])
                                            .speed(0.0005)
                                            .clamp_range(0.0..=Float::MAX),
                                    ),
                                    &mut update_parent,
                                );
                                update_on_drag_or_lost_focus(
                                    ui.add(
                                        egui::DragValue::new(&mut c[2])
                                            .speed(0.0005)
                                            .clamp_range(0.0..=Float::MAX),
                                    ),
                                    &mut update_parent,
                                );
                            });
                        });
                    });
                }
            });
            update_parent
        }
    }
}

test_sample_equal_eval_over_pdf!(Sellmeier, SellmeierConfig::default(), 1000);
test_sample_and_pdf_consistent!(Sellmeier, SellmeierConfig::default(), 1000);
