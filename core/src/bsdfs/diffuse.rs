use super::BsdfInterface;
use crate::{
    base::{
        bitmap::DataFormat,
        configparsing::{variants::texture_or_reflectance_spectrum, Configurable, TnkiConfigId},
        frame::Frame,
        records::{BsdfLobe, BsdfRecord, ItsRecord, Measure},
        spectrum::{SpectralPdf, Spectrum, Zero},
        warp, INV_PI,
    },
    gen_struct_config,
    samplers::{Sampler, SamplerInterface},
    test_sample_and_pdf_consistent, test_sample_equal_eval_over_pdf,
    textures::{ConstantSpectrumConfig, Texture, TextureConfig, TextureInterface},
};
use core::fmt::Debug;

#[cfg(feature = "forward_autodiff")]
use crate::base::FloatTrait;

/// A lambertian diffuse BSDF with a given reflectance albedo
/// If created with a color sets a constant texture
#[derive(Debug, Clone)]
pub struct Diffuse {
    /// The albedo of the diffuse bsdf
    albedo: Texture,
    /// A unique id in sync with the associated configuration
    config_id: TnkiConfigId,
}

gen_struct_config!(DiffuseConfig for Diffuse, {
    #[serde(deserialize_with = "texture_or_reflectance_spectrum")]
    albedo: TextureConfig = ConstantSpectrumConfig::default().into(),
});

impl From<DiffuseConfig> for Diffuse {
    /// Create a new diffuse BSDF with the given albedo
    fn from(mut config: DiffuseConfig) -> Diffuse {
        let config_id = config.id();
        if let TextureConfig::BitmapTexture(config) = &mut config.albedo {
            if let DataFormat::Auto = config.format {
                config.format = DataFormat::ReflectanceRgb;
            }
        }

        Diffuse {
            albedo: config.albedo.into(),
            config_id,
        }
    }
}

impl BsdfInterface for Diffuse {
    fn sample_and_pdf(
        &self,
        bsdf_rec: &mut BsdfRecord,
        sampler: &mut Sampler,
    ) -> (Spectrum, SpectralPdf) {
        // Check that we are on the correct side of the hemisphere
        if Frame::cos_theta(&bsdf_rec.wi) <= 0.0 {
            return (Spectrum::zero(), SpectralPdf::zero());
        }
        bsdf_rec.wo = Some(warp::square_to_cosine_hemisphere(sampler.next_2d()));
        bsdf_rec.sampled_lobe = BsdfLobe::DIFFUSE_REFLECTION;
        (
            self.albedo.eval(bsdf_rec.its),
            SpectralPdf::from(warp::square_to_cosine_hemisphere_pdf(&bsdf_rec.wo.unwrap())),
        )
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
        self.albedo.eval(bsdf_rec.its) * INV_PI * Frame::cos_theta(wo)
    }

    /// Returns the pdf of sampling that BRDF
    fn pdf(&self, bsdf_rec: &BsdfRecord) -> SpectralPdf {
        // We importance sample the lambertian bsdf with a cosine weighted hemisphere pdf
        let wo = &bsdf_rec
            .wo
            .expect("Cannot evaluate the record for an unkown outgoing direction");

        if bsdf_rec.measure != Measure::SolidAngle
            || Frame::cos_theta(&bsdf_rec.wi) <= 0.0
            || Frame::cos_theta(wo) <= 0.0
        {
            return SpectralPdf::zero();
        }
        SpectralPdf::from(warp::square_to_cosine_hemisphere_pdf(wo))
    }

    fn lobes(&self, _its: &ItsRecord) -> BsdfLobe {
        BsdfLobe::DIFFUSE_REFLECTION | BsdfLobe::FRONT_SIDE
    }

    fn config_id(&self) -> TnkiConfigId {
        self.config_id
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

    impl UpdateWith<DiffuseConfig> for Diffuse {
        fn update_with(&mut self, mut config: DiffuseConfig) {
            if self.config_id != config.id() {
                debug!("Updating from a configurable with a distinct id!");
            }

            if let TextureConfig::BitmapTexture(config) = &mut config.albedo {
                if let DataFormat::Auto = config.format {
                    config.format = DataFormat::ReflectanceRgb;
                }
            }
            self.albedo.update_with(config.albedo);
        }
    }

    impl ConfigurableUi for DiffuseConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::Context,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            egui::CollapsingHeader::new("albedo")
                .id_source(format!("albedo_{:?}", self.id()))
                .default_open(true)
                .show(ui, |ui| {
                    if self.albedo.configurable_ui(ui, ctx, scene_edits) {
                        update_parent = true;
                    }
                });

            update_parent
        }
    }
}

test_sample_equal_eval_over_pdf!(Diffuse, DiffuseConfig::default(), 1000);
test_sample_and_pdf_consistent!(Diffuse, DiffuseConfig::default(), 1000);
