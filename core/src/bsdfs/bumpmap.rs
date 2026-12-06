use super::{Bsdf, BsdfConfig, BsdfInterface, BsdfKey, DiffuseConfig};

use crate::{
    base::{
        color,
        configparsing::{Configurable, TnkiConfigId},
        frame::Frame,
        records::{BsdfLobe, BsdfRecord, ItsRecord},
        spectrum::{SpectralPdf, Spectrum, Zero},
        vector::*,
        ScalarFloat,
    },
    gen_struct_config,
    samplers::Sampler,
    test_sample_and_pdf_consistent, test_sample_equal_eval_over_pdf,
    textures::{BitmapTexture, BitmapTextureConfig, TextureInterface},
};
use slotmap::Key;
use std::fmt::Debug;

/// Bump mapping can be applied to bsdfs to increases the details without
/// the use of more complex geometry.
#[derive(Clone, Debug)]
pub struct BumpMap {
    /// The underlying texture used for displacement
    bitmap: BitmapTexture,
    /// The nested bsdf that will be evaluated
    bsdf: BsdfKey,
    /// The displacement delta used TODO: use screen-space displacement and filtering
    epsilon: ScalarFloat,
    /// The inverse of the displacement delta used TODO: use screen-space displacement
    inv_epsilon: ScalarFloat,
    /// A unique id in sync with the associated configuration
    config_id: TnkiConfigId,
}

gen_struct_config!(BumpMapConfig for BumpMap, {
    epsilon : ScalarFloat = 0.001,
    #[serde(alias = "texture")]
    bitmap: BitmapTextureConfig = BitmapTextureConfig::default(),
    bsdf: Box<BsdfConfig> = Box::new(BsdfConfig::from(DiffuseConfig::default())),
});

impl From<BumpMapConfig> for BumpMap {
    /// Create a new bumpmap from the given configuration
    fn from(config: BumpMapConfig) -> BumpMap {
        let config_id = config.id();

        BumpMap {
            bitmap: config.bitmap.into(),
            bsdf: BsdfKey::null(),
            epsilon: config.epsilon,
            inv_epsilon: 1.0 / config.epsilon,
            config_id,
        }
    }
}

impl BumpMap {
    /// Computes the new displaced frame that will be used for the underlying bsdf
    /// evaluation.
    pub fn displaced_frame(&self, its: &ItsRecord) -> Frame {
        // Evaluate the bitmap at the required deltas
        let eval = self.bitmap.eval_float3(&its.uv);
        let eval_du = self
            .bitmap
            .eval_float3(&Point2f::new(its.uv.x + self.epsilon, its.uv.y));
        let eval_dv = self
            .bitmap
            .eval_float3(&Point2f::new(its.uv.x, its.uv.y + self.epsilon));

        // Using an epsilon to compute the derivative is very inacurate and we thus add
        // a parameter for the user to allow better fine-tuning
        let grad_du = color::rgb_to_lum(&((eval_du - eval) * self.inv_epsilon));
        let grad_dv = color::rgb_to_lum(&((eval_dv - eval) * self.inv_epsilon));

        // We ignore the dndu and dndv terms for now. TODO: add it
        let dpdu: Vector3f = its.dpdu + (grad_du - its.sh_frame.n.dot(&its.dpdu)) * its.sh_frame.n;
        let dpdv: Vector3f = its.dpdv + (grad_dv - its.sh_frame.n.dot(&its.dpdv)) * its.sh_frame.n;
        let n = dpdu.cross(&dpdv).normalize();

        let mut displaced_frame = Frame::from_n_dpdu(n, dpdu);

        // Make sure the new shadowing frame still points in the same hemisphere
        if its.geo_frame.n.dot(&displaced_frame.n) < 0.0 {
            displaced_frame.n = -displaced_frame.n;
        }
        displaced_frame
    }

    /// Returns a reference to the nested bsdf
    #[inline]
    pub fn bsdf<'a>(&self, its: &'a ItsRecord) -> &'a Bsdf {
        its.scene.bsdf(self.bsdf)
    }

    /// Returns the key used to reference the nested bsdf
    pub fn bsdf_key(&self) -> BsdfKey {
        self.bsdf
    }

    /// Sets the referenced bsdf
    pub fn set_bsdf(&mut self, bsdf: BsdfKey) {
        self.bsdf = bsdf;
    }
}

impl BsdfInterface for BumpMap {
    fn sample_and_pdf(
        &self,
        bsdf_rec: &mut BsdfRecord,
        sampler: &mut Sampler,
    ) -> (Spectrum, SpectralPdf) {
        let mut displaced_its = bsdf_rec.its.clone();
        // Get the perturbed frame
        displaced_its.sh_frame = self.displaced_frame(bsdf_rec.its);
        // Get wi in the displaced frame coordinate system
        displaced_its.wi = displaced_its.to_local(&bsdf_rec.its.to_world(&bsdf_rec.wi));

        // Create the record to be used by the underlying bsdf
        let mut displaced_bsdf_rec = BsdfRecord::from_its(&displaced_its);
        let (sampled, pdf) = self
            .bsdf(&displaced_its)
            .sample_and_pdf(&mut displaced_bsdf_rec, sampler);

        // If the contribution is not null handle the transformation back to the original frame
        if !pdf.is_zero() {
            let displaced_wo = displaced_bsdf_rec.wo.unwrap();
            bsdf_rec.wo = Some(
                bsdf_rec
                    .its
                    .to_local(&displaced_its.to_world(&displaced_wo)),
            );

            // Check if in the same hemisphere
            if Frame::cos_theta(&bsdf_rec.wo.unwrap()) * Frame::cos_theta(&displaced_wo) <= 0.0 {
                (Spectrum::zero(), SpectralPdf::zero())
            } else {
                bsdf_rec.eta = displaced_bsdf_rec.eta;
                bsdf_rec.sampled_lobe = displaced_bsdf_rec.sampled_lobe;

                (sampled, pdf)
            }
        } else {
            (Spectrum::zero(), SpectralPdf::zero())
        }
    }

    fn eval(&self, bsdf_rec: &BsdfRecord) -> Spectrum {
        let wo = &bsdf_rec
            .wo
            .expect("Cannot evaluate the record for an unkown outgoing direction");

        let mut displaced_its = bsdf_rec.its.clone();
        // Set displaced frame
        displaced_its.sh_frame = self.displaced_frame(bsdf_rec.its);

        // Transform local directions
        let displaced_wo = displaced_its.to_local(&bsdf_rec.its.to_world(wo));
        displaced_its.wi = displaced_its.to_local(&bsdf_rec.its.to_world(&bsdf_rec.wi));

        // Create a new displaced query
        let mut displaced_bsdf_rec = BsdfRecord::from_its(&displaced_its).with_wo(displaced_wo);

        // Check if in the same hemisphere
        if Frame::cos_theta(wo) * Frame::cos_theta(&displaced_wo) <= 0.0 {
            Spectrum::zero()
        } else {
            displaced_bsdf_rec.eta = bsdf_rec.eta;
            displaced_bsdf_rec.sampled_lobe = bsdf_rec.sampled_lobe;

            self.bsdf(&displaced_its).eval(&displaced_bsdf_rec)
        }
    }

    fn pdf(&self, bsdf_rec: &BsdfRecord) -> SpectralPdf {
        let wo = &bsdf_rec
            .wo
            .expect("Cannot evaluate the record for an unkown outgoing direction");

        let mut displaced_its = bsdf_rec.its.clone();
        // Set displaced frame
        displaced_its.sh_frame = self.displaced_frame(bsdf_rec.its);

        // Transform local directions
        let displaced_wo = displaced_its.to_local(&bsdf_rec.its.to_world(wo));
        displaced_its.wi = displaced_its.to_local(&bsdf_rec.its.to_world(&bsdf_rec.wi));

        // Create a new displaced query
        let mut displaced_bsdf_rec = BsdfRecord::from_its(&displaced_its).with_wo(displaced_wo);

        // Check if in the same hemisphere
        if Frame::cos_theta(wo) * Frame::cos_theta(&displaced_wo) <= 0.0 {
            SpectralPdf::zero()
        } else {
            displaced_bsdf_rec.eta = bsdf_rec.eta;
            displaced_bsdf_rec.sampled_lobe = bsdf_rec.sampled_lobe;
            self.bsdf(&displaced_its).pdf(&displaced_bsdf_rec)
        }
    }

    fn lobes(&self, its: &ItsRecord) -> BsdfLobe {
        its.scene.bsdf(self.bsdf).lobes(its)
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

    impl UpdateWith<BumpMapConfig> for BumpMap {
        fn update_with(&mut self, config: BumpMapConfig) {
            if self.config_id != config.id() {
                debug!("Updating from a configurable with a distinct id!");
            }
            self.bitmap.update_with(config.bitmap);
            self.epsilon = config.epsilon;
            self.inv_epsilon = 1.0 / self.epsilon;
        }
    }

    impl ConfigurableUi for BumpMapConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::Context,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label("epsilon");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.epsilon)
                                .clamp_range(1e-6..=ScalarFloat::MAX)
                                .speed(0.001),
                        ),
                        &mut update_parent,
                    );
                });

                egui::CollapsingHeader::new("bitmap")
                    .id_source(self.id())
                    .default_open(true)
                    .show(ui, |ui| {
                        if self.bitmap.configurable_ui(ui, ctx, scene_edits) {
                            update_parent = true;
                        }
                    });

                ui.add_space(4.0);
                ui.group(|ui| {
                    ui.colored_label(egui::Color32::from_rgb(100, 150, 250), "\tnested bsdf");
                    ui.add_space(-4.0);
                    ui.separator();
                    self.bsdf.configurable_ui(ui, ctx, scene_edits);
                });
            });
            update_parent
        }
    }
}

test_sample_equal_eval_over_pdf!(BumpMap, BumpMapConfig::default(), 1000);
test_sample_and_pdf_consistent!(BumpMap, BumpMapConfig::default(), 1000);
