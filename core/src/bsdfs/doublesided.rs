use slotmap::Key;

use super::{Bsdf, BsdfConfig, BsdfInterface, DiffuseConfig};

use crate::{
    base::{
        configparsing::{Configurable, TnkiConfigId},
        frame::Frame,
        records::{BsdfLobe, BsdfRecord, ItsRecord},
        spectrum::{SpectralPdf, Spectrum},
    },
    gen_struct_config,
    samplers::Sampler,
    scene::BsdfKey,
    test_sample_and_pdf_consistent, test_sample_equal_eval_over_pdf,
};
use std::fmt::Debug;

/// The bumpmap bsdf does no
#[derive(Clone)]
pub struct DoubleSided {
    /// The nested bsdf that will be evaluated when hitting the front
    bsdf: BsdfKey,
    /// The nested bsdf that will be evaluated when hitting the back
    /// If none specified it will use the front one by default
    back_bsdf: BsdfKey,
    /// A unique id in sync with the associated configuration
    config_id: TnkiConfigId,
}

gen_struct_config!(DoubleSidedConfig for DoubleSided, {
    bsdf: Box<BsdfConfig> = Box::new(BsdfConfig::from(DiffuseConfig::default())),
    back_bsdf: Option<Box<BsdfConfig>> = None,
});

impl From<DoubleSidedConfig> for DoubleSided {
    /// Create a new double-sided texture from the given config
    fn from(config: DoubleSidedConfig) -> DoubleSided {
        let config_id = config.id();

        DoubleSided {
            bsdf: BsdfKey::null(),
            back_bsdf: BsdfKey::null(),
            config_id,
        }
    }
}

impl DoubleSided {
    /// Returns a reference to the nested front bsdf
    #[inline]
    pub fn bsdf<'a>(&self, its: &'a ItsRecord) -> &'a Bsdf {
        its.scene.bsdf(self.bsdf)
    }

    /// Returns the key used to reference the nested front bsdf
    pub fn bsdf_key(&self) -> BsdfKey {
        self.bsdf
    }

    /// Sets the referenced front bsdf
    pub fn set_bsdf(&mut self, bsdf: BsdfKey) {
        self.bsdf = bsdf;
    }

    /// Returns a reference to the nested back bsdf
    #[inline]
    pub fn back_bsdf<'a>(&self, its: &'a ItsRecord) -> &'a Bsdf {
        its.scene.bsdf(self.bsdf)
    }

    /// Returns the key used to reference the nested back bsdf
    pub fn back_bsdf_key(&self) -> BsdfKey {
        self.back_bsdf
    }

    /// Sets the referenced back bsdf
    pub fn set_back_bsdf(&mut self, bsdf: BsdfKey) {
        self.back_bsdf = bsdf;
    }
}

impl BsdfInterface for DoubleSided {
    fn sample_and_pdf(
        &self,
        bsdf_rec: &mut BsdfRecord,
        sampler: &mut Sampler,
    ) -> (Spectrum, SpectralPdf) {
        if Frame::cos_theta(&bsdf_rec.wi) > 0.0 {
            self.bsdf(bsdf_rec.its).sample_and_pdf(bsdf_rec, sampler)
        } else {
            // flip the ingoing direction to simulate a front-like material
            bsdf_rec.wi.z = -bsdf_rec.wi.z;
            let (sampled, pdf) = self
                .back_bsdf(bsdf_rec.its)
                .sample_and_pdf(bsdf_rec, sampler);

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
            self.bsdf(bsdf_rec.its).eval(bsdf_rec)
        } else {
            let mut flipped_rec = bsdf_rec.clone();

            // Revert the directions sampled
            flipped_rec.wi.z = -bsdf_rec.wi.z;
            if let Some(wo) = flipped_rec.wo.as_mut() {
                wo.z = -wo.z;
            }

            self.back_bsdf(bsdf_rec.its).eval(&flipped_rec)
        }
    }

    fn pdf(&self, bsdf_rec: &BsdfRecord) -> SpectralPdf {
        if Frame::cos_theta(&bsdf_rec.wi) > 0.0 {
            self.bsdf(bsdf_rec.its).pdf(bsdf_rec)
        } else {
            let mut flipped_rec = bsdf_rec.clone();

            // Revert the directions sampled
            flipped_rec.wi.z = -bsdf_rec.wi.z;
            if let Some(wo) = flipped_rec.wo.as_mut() {
                wo.z = -wo.z;
            }

            self.back_bsdf(bsdf_rec.its).pdf(&flipped_rec)
        }
    }

    fn lobes(&self, its: &ItsRecord) -> BsdfLobe {
        its.scene.bsdf(self.bsdf).lobes(its)
            | its.scene.bsdf(self.back_bsdf).lobes(its)
            | BsdfLobe::BACK_SIDE
            | BsdfLobe::FRONT_SIDE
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
            front_bsdf : {:?},
            back_bsdf : {:?}
        ]",
            self.bsdf, self.back_bsdf
        )
    }
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;
    use crate::{
        base::configparsing::ui::{ConfigurableUi, UpdateWith},
        scene::SceneEdit,
    };
    use std::collections::HashMap;

    impl UpdateWith<DoubleSidedConfig> for DoubleSided {
        fn update_with(&mut self, config: DoubleSidedConfig) {
            if self.config_id != config.id() {
                debug!("Updating from a configurable with a distinct id!");
            }
        }
    }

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
                    ui.colored_label(egui::Color32::from_rgb(100, 150, 250), "\tbsdf");
                    ui.add_space(-4.0);
                    ui.separator();
                    ui.vertical(|ui| {
                        if self.bsdf.configurable_ui(ui, ctx, scene_edits) {
                            update_parent = true;
                        }
                    });
                });

                if let Some(back_bsdf) = &mut self.back_bsdf {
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
                        self.back_bsdf = None;
                        update_parent = true;
                    }
                } else {
                    if ui
                        .button("➕ 🌗")
                        .on_hover_text("Add a distinct back bsdf")
                        .clicked()
                    {
                        self.back_bsdf = Some(Box::new(BsdfConfig::default()));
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
