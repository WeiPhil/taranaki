use super::{Bsdf, BsdfConfig, BsdfInterface, DiffuseConfig};

use crate::{
    base::records::{BsdfLobe, BsdfRecord},
    base::{
        configparsing::{Configurable, TnkiConfigId, UpdateWith},
        frame::Frame,
        spectrum::{SpectralPdf, Spectrum},
    },
    gen_struct_config,
    samplers::Sampler,
    test_sample_and_pdf_consistent, test_sample_equal_eval_over_pdf,
};
use std::fmt::Debug;

/// The bumpmap bsdf does no
#[derive(Clone)]
pub struct DoubleSided {
    /// The nested bsdf that will be evaluated when hitting the front
    bsdf: Box<Bsdf>,
    /// The nested bsdf that will be evaluated when hitting the back
    /// If none specified it will use the front one by default
    bsdf_back: Box<Bsdf>,
    /// A unique id in sync with the associated configuration
    config_id: TnkiConfigId,
}

gen_struct_config!(DoubleSidedConfig for DoubleSided, {
    bsdf: Box<BsdfConfig> = Box::new(BsdfConfig::from(DiffuseConfig::default())),
    bsdf_back: Option<Box<BsdfConfig>> = None,
});

impl From<DoubleSidedConfig> for DoubleSided {
    /// Create a new double-sided texture from the given config
    fn from(config: DoubleSidedConfig) -> DoubleSided {
        // TODO : check no transmission in materials
        let config_id = config.id();
        let bsdf = Box::new(Bsdf::from(*config.bsdf));
        let bsdf_back = if let Some(config_bsdf_back) = config.bsdf_back {
            Box::new(Bsdf::from(*config_bsdf_back))
        } else {
            bsdf.clone()
        };

        if !(bsdf.lobes() & BsdfLobe::TRANSMISSION).is_empty()
            || !(bsdf_back.lobes() & BsdfLobe::TRANSMISSION).is_empty()
        {
            panic!("Double-sided bsdfs can't contain any transmission lobe!");
        }

        DoubleSided {
            bsdf,
            bsdf_back,
            config_id,
        }
    }
}
impl UpdateWith<DoubleSidedConfig> for DoubleSided {}

impl DoubleSided {
    /// Returns a reference to the nested front bsdf
    pub fn bsdf_front(&self) -> &Bsdf {
        &self.bsdf
    }

    /// Returns a reference to the nested back bsdf
    pub fn bsdf_back(&self) -> &Bsdf {
        &self.bsdf_back
    }
}

impl BsdfInterface for DoubleSided {
    fn sample_and_pdf(
        &self,
        bsdf_rec: &mut BsdfRecord,
        sampler: &mut Sampler,
    ) -> (Spectrum, SpectralPdf) {
        if Frame::cos_theta(&bsdf_rec.wi) > 0.0 {
            self.bsdf.sample_and_pdf(bsdf_rec, sampler)
        } else {
            // flip the ingoing direction to simulate a front-like material
            bsdf_rec.wi.z = -bsdf_rec.wi.z;
            let (sampled, pdf) = self.bsdf_back.sample_and_pdf(bsdf_rec, sampler);

            // Revert the directions sampled
            bsdf_rec.wi.z = -bsdf_rec.wi.z;
            if let Some(wo) = bsdf_rec.wo.as_mut() {
                wo.z = -wo.z;
            }
            (sampled, pdf)
        }
    }

    fn eval(&self, bsdf_rec: &BsdfRecord) -> Spectrum {
        if Frame::cos_theta(&bsdf_rec.wi) > 0.0 {
            self.bsdf.eval(bsdf_rec)
        } else {
            let mut flipped_rec = bsdf_rec.clone();

            // Revert the directions sampled
            flipped_rec.wi.z = -bsdf_rec.wi.z;
            if let Some(wo) = flipped_rec.wo.as_mut() {
                wo.z = -wo.z;
            }

            self.bsdf_back.eval(&flipped_rec)
        }
    }

    fn pdf(&self, bsdf_rec: &BsdfRecord) -> SpectralPdf {
        if Frame::cos_theta(&bsdf_rec.wi) > 0.0 {
            self.bsdf.pdf(bsdf_rec)
        } else {
            let mut flipped_rec = bsdf_rec.clone();

            // Revert the directions sampled
            flipped_rec.wi.z = -bsdf_rec.wi.z;
            if let Some(wo) = flipped_rec.wo.as_mut() {
                wo.z = -wo.z;
            }

            self.bsdf_back.pdf(&flipped_rec)
        }
    }

    fn lobes(&self) -> BsdfLobe {
        self.bsdf.lobes() | self.bsdf_back.lobes() | BsdfLobe::BACK_SIDE | BsdfLobe::FRONT_SIDE
    }

    fn config_id(&self) -> TnkiConfigId {
        self.config_id
    }
}

impl Debug for DoubleSided {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "DoubleSided [
            bsdf_front : {:?},
            bsdf_back : {:?}
        ]",
            self.bsdf, self.bsdf_back
        )
    }
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;
    use crate::{base::configparsing::ui::ConfigurableUi, scene::SceneEdit};
    use std::collections::HashMap;

    impl ConfigurableUi for DoubleSidedConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.vertical(|ui| {
                ui.group(|ui| {
                    ui.colored_label(egui::Color32::from_rgb(100, 150, 250), "\tfront bsdf");
                    ui.add_space(-4.0);
                    ui.separator();
                    ui.vertical(|ui| {
                        if self.bsdf.configurable_ui(ui, ctx, scene_edits) {
                            update_parent = true;
                        }
                    });
                });

                if let Some(back_bsdf) = &mut self.bsdf_back {
                    ui.add_space(4.0);

                    let mut remove_back_bsdf = false;
                    ui.group(|ui| {
                        ui.colored_label(egui::Color32::from_rgb(100, 150, 250), "\tback bsdf");
                        ui.add_space(-4.0);
                        ui.separator();
                        ui.vertical(|ui| {
                            if back_bsdf.configurable_ui(ui, ctx, scene_edits) {
                                update_parent = true;
                            }
                        });
                        if ui
                            .add(egui::Button::new(
                                egui::RichText::new("🗑")
                                    .color(egui::Color32::from_rgb(200, 100, 100)),
                            ))
                            .on_hover_text("Remove the back bsdf")
                            .clicked()
                        {
                            remove_back_bsdf = true;
                        }
                    });
                    if remove_back_bsdf {
                        self.bsdf_back = None;
                        update_parent = true;
                    }
                } else {
                    if ui
                        .button("➕ 🌗")
                        .on_hover_text("Add a back bsdf")
                        .clicked()
                    {
                        self.bsdf_back = Some(Box::new(BsdfConfig::default()));
                        update_parent = true;
                    }
                }
            });
            update_parent
        }
    }
}

test_sample_equal_eval_over_pdf!(DoubleSided, DoubleSidedConfig::default(), 1000);
test_sample_and_pdf_consistent!(DoubleSided, DoubleSidedConfig::default(), 1000);
