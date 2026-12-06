use super::{Bsdf, BsdfConfig, BsdfInterface, BsdfKey, DiffuseConfig};

use crate::{
    base::{
        bitmap::DataFormat,
        configparsing::{Configurable, TnkiConfigId},
        frame::Frame,
        optics::reflect_around,
        records::{BsdfLobe, BsdfRecord, ItsRecord},
        spectrum::{SpectralPdf, Spectrum, Zero},
        vector::*,
    },
    gen_struct_config,
    samplers::Sampler,
    test_sample_and_pdf_consistent, test_sample_equal_eval_over_pdf,
    textures::{BitmapTexture, BitmapTextureConfig, TextureInterface},
};
use serde::{de, Deserialize, Deserializer, Serialize};
use slotmap::Key;
use std::fmt::Debug;

/// Normal mapping can be applied to bsdfs to increases the details without
/// the use of more complex geometry.
#[derive(Clone)]
pub struct NormalMap {
    /// The bitmap texture used for displacement
    bitmap: BitmapTexture,
    /// The nested bsdf that will be evaluated
    bsdf: BsdfKey,
    /// Strategy used when handling the normal mapping
    strategy: NormalMapStrategy,
    /// A unique id in sync with the associated configuration
    config_id: TnkiConfigId,
}

#[derive(Copy, Clone, Debug, Serialize, PartialEq)]
pub enum NormalMapStrategy {
    Auto,
    Unaltered,
    Flip,
}

impl Default for NormalMapStrategy {
    fn default() -> Self {
        NormalMapStrategy::Auto
    }
}

impl Configurable for NormalMapStrategy {
    fn id(&self) -> TnkiConfigId {
        TnkiConfigId::invalid()
    }
}

gen_struct_config!(NormalMapConfig for NormalMap, {
    #[serde(deserialize_with="from_normal_map_strategy")]
    strategy: NormalMapStrategy = NormalMapStrategy::default(),
    #[serde(alias = "texture")]
    bitmap: BitmapTextureConfig = BitmapTextureConfig::default(),
    bsdf: Box<BsdfConfig> = Box::new(BsdfConfig::from(DiffuseConfig::default())),
});

impl From<NormalMapConfig> for NormalMap {
    /// Create a new constant texture with the given color
    fn from(mut config: NormalMapConfig) -> NormalMap {
        let config_id = config.id();
        // Normal maps are usually authored in linear space, we assume the source
        // is linear if the user didn't specified a specific format
        if config.bitmap.format == DataFormat::Auto {
            config.bitmap.format = DataFormat::Raw3;
        }
        let mut strategy = config.strategy;
        // If the user hasn't requested a specific strategy choose
        // the most adapted for the underlying bsdf
        // TODO : Do this in an appropriate configure function
        if let NormalMapStrategy::Auto = config.strategy {
            // strategy = if !(bsdf.lobes() & BsdfLobe::TRANSMISSION).is_empty() {
            //     NormalMapStrategy::Unaltered
            // } else {
            strategy = NormalMapStrategy::Flip
            // }
        }

        NormalMap {
            bitmap: config.bitmap.into(),
            bsdf: BsdfKey::null(),
            strategy,
            config_id,
        }
    }
}

impl NormalMap {
    /// Computes the new displaced frame that will be used for the underlying bsdf
    /// evaluation.
    pub fn displaced_frame(&self, its: &ItsRecord) -> Frame {
        // Evaluate the texture to get the normal (assuming local coordinates) and rescale it to be between -1 and 1
        let mut n = 2.0 * self.bitmap.eval_float3(&its.uv) - Vector3f::repeat(1.0);

        if let NormalMapStrategy::Flip = self.strategy {
            let wi = if Frame::cos_theta(&its.wi) < 0.0 { -its.wi } else { its.wi };
            if wi.dot(&n) <= 0.0 {
                n.x = -n.x;
                n.y = -n.y;
            }

            let mut reflected = reflect_around(&wi, &n);
            if Frame::cos_theta(&reflected) <= 0.0 {
                // Pulling up normals (as described at p. 46 of https://arxiv.org/abs/1705.01263)
                reflected = (reflected - reflected.dot(&wi) * 1.01 * wi).normalize();
                n = (wi + reflected).normalize();
            }
        }

        Frame::from_n_dpdu(its.to_world(&n).normalize(), its.dpdu)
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

impl BsdfInterface for NormalMap {
    fn sample(&self, bsdf_rec: &mut BsdfRecord, sampler: &mut Sampler) -> Spectrum {
        let mut displaced_its = bsdf_rec.its.clone();
        // Get the perturbed frame
        displaced_its.sh_frame = self.displaced_frame(bsdf_rec.its);
        // Get wi in the displaced frame coordinate system
        displaced_its.wi = displaced_its.to_local(&bsdf_rec.its.to_world(&bsdf_rec.wi));

        // Create the record to be used by the underlying bsdf
        let mut displaced_bsdf_rec = BsdfRecord::from_its(&displaced_its);
        let sampled = self
            .bsdf(&displaced_its)
            .sample(&mut displaced_bsdf_rec, sampler);

        // If the contribution is not null handle the transformation back to the original frame
        if !sampled.is_zero() {
            let displaced_wo = displaced_bsdf_rec.wo.unwrap();
            bsdf_rec.wo = Some(
                bsdf_rec
                    .its
                    .to_local(&displaced_its.to_world(&displaced_wo)),
            );

            // Check if in the same hemisphere
            if Frame::cos_theta(&bsdf_rec.wo.unwrap()) * Frame::cos_theta(&displaced_wo) <= 0.0 {
                Spectrum::zero()
            } else {
                bsdf_rec.eta = displaced_bsdf_rec.eta;
                bsdf_rec.sampled_lobe = displaced_bsdf_rec.sampled_lobe;
                sampled
            }
        } else {
            Spectrum::zero()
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

    fn lobes(&self, its: &ItsRecord) -> BsdfLobe {
        its.scene.bsdf(self.bsdf).lobes(its)
    }

    fn config_id(&self) -> TnkiConfigId {
        self.config_id
    }
}

impl Debug for NormalMap {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "NormalMap [
            bsdf : {:?}, 
            bitmap : {:?}
        ]",
            self.bsdf, self.bitmap
        )
    }
}

///  Helper to safely parse normal mapping strategies
fn from_normal_map_strategy<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<NormalMapStrategy, D::Error> {
    match toml::Value::deserialize(deserializer)? {
        toml::Value::String(value) => match value.to_ascii_lowercase().as_ref() {
            "auto" => Ok(NormalMapStrategy::Auto),
            "unaltered" => Ok(NormalMapStrategy::Unaltered),
            "flip" => Ok(NormalMapStrategy::Flip),
            _ => Err(de::Error::custom(
                "strategy : expected one of 'naive' or 'flip'",
            )),
        },
        _ => Err(de::Error::custom(
            "strategy : expected one of 'naive' or 'flip'",
        )),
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

    impl UpdateWith<NormalMapConfig> for NormalMap {
        fn update_with(&mut self, config: NormalMapConfig) {
            if self.config_id != config.id() {
                debug!("Updating from a configurable with a distinct id!");
            }
            self.bitmap.update_with(config.bitmap);
        }
    }

    impl ConfigurableUi for NormalMapConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::Context,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.vertical(|ui| {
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
                    if self.bsdf.configurable_ui(ui, ctx, scene_edits) {
                        update_parent = true;
                    }
                });
            });
            update_parent
        }
    }
}

test_sample_equal_eval_over_pdf!(NormalMap, NormalMapConfig::default(), 1000);
test_sample_and_pdf_consistent!(NormalMap, NormalMapConfig::default(), 1000, 1e-5);
