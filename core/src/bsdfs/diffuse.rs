use super::BsdfPlugin;
use crate::{
    base::{
        bitmap::DataFormat,
        configparsing::{variants::texture_or_reflectance_spectrum, Configurable, TnkiConfigId},
        frame::Frame,
        records::{BsdfLobe, BsdfRecord, Measure},
        spectrum::{rgb::RgbSpectrum, Spectrum, Zero},
        vector::*,
        warp, Float, INV_PI,
    },
    samplers::{Sampler, SamplerPlugin},
};
use crate::{
    gen_struct_config,
    textures::TextureConfig,
    textures::{Texture, TexturePlugin},
};
use core::fmt::Debug;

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
    albedo: TextureConfig where "default_albedo" = TextureConfig::from(RgbSpectrum::Reflectance{ rgb : Color3f::repeat(0.5)})
});

impl Diffuse {
    /// Create a new diffuse BSDF with the given albedo
    pub fn new(mut config: DiffuseConfig) -> Diffuse {
        let config_id = config.id();
        if let TextureConfig::Bitmap(config) = &mut config.albedo {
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

impl BsdfPlugin for Diffuse {
    fn sample(&self, bsdf_rec: &mut BsdfRecord, sampler: &mut Sampler) -> Spectrum {
        // Check that we are on the correct side of the hemisphere
        if Frame::cos_theta(&bsdf_rec.wi) <= 0.0 {
            return Spectrum::zero();
        }
        bsdf_rec.wo = Some(warp::square_to_cosine_hemisphere(sampler.next_2d()));
        bsdf_rec.sampled_lobe = BsdfLobe::DIFFUSE_REFLECTION;
        bsdf_rec.eta = 1.0;
        self.albedo.eval(bsdf_rec.its)
    }

    fn eval(&self, bsdf_rec: &BsdfRecord) -> Spectrum {
        if let Some(wo) = &bsdf_rec.wo {
            // Check that we are on the correct side of the hemisphere
            if bsdf_rec.measure != Measure::SolidAngle
                || Frame::cos_theta(&bsdf_rec.wi) <= 0.0
                || Frame::cos_theta(wo) <= 0.0
            {
                return Spectrum::zero();
            }
            self.albedo.eval(bsdf_rec.its) * INV_PI * Frame::cos_theta(wo)
        } else {
            panic!("Cannot evaluate the material for an unkown outgoing direction")
        }
    }

    /// Returns the pdf of sampling that BRDF
    fn pdf(&self, bsdf_rec: &BsdfRecord) -> Float {
        // We importance sample the lambertian bsdf with a cosine weighted hemisphere pdf
        if let Some(wo) = &bsdf_rec.wo {
            if bsdf_rec.measure != Measure::SolidAngle
                || Frame::cos_theta(&bsdf_rec.wi) <= 0.0
                || Frame::cos_theta(wo) <= 0.0
            {
                return 0.0;
            }
            warp::square_to_cosine_hemisphere_pdf(wo)
        } else {
            panic!("Cannot evaluate the pdf for an unkown outgoing direction")
        }
    }

    fn sample_and_pdf(
        &self,
        bsdf_rec: &mut BsdfRecord,
        sampler: &mut Sampler,
    ) -> (Spectrum, Float) {
        // Check that we are on the correct side of the hemisphere
        if Frame::cos_theta(&bsdf_rec.wi) <= 0.0 {
            return (Spectrum::zero(), 0.0);
        }
        bsdf_rec.wo = Some(warp::square_to_cosine_hemisphere(sampler.next_2d()));
        bsdf_rec.sampled_lobe = BsdfLobe::DIFFUSE_REFLECTION;
        (
            self.albedo.eval(bsdf_rec.its),
            warp::square_to_cosine_hemisphere_pdf(&bsdf_rec.wo.unwrap()),
        )
    }

    fn lobes(&self) -> BsdfLobe {
        BsdfLobe::DIFFUSE_REFLECTION | BsdfLobe::FRONT_SIDE
    }

    fn config_id(&self) -> TnkiConfigId {
        self.config_id
    }
}

#[test]
#[cfg(feature = "rgb")]
fn sample_equal_eval_over_pdf() {
    use crate::base::records::*;
    use crate::bsdfs::*;
    use crate::samplers::*;
    use crate::shapes::*;
    use approx::abs_diff_eq;

    let mut sampler = Sampler::Independent(IndependentConfig::default().into());

    let bsdf: Bsdf = Bsdf::Diffuse(DiffuseConfig::default().into());
    let dummy_shape: Sphere = SphereConfig::default().into();

    let frame = Frame::from_vector(Normal3f::new(0.0, 1.0, 0.0));

    for wi in (0..1000)
        .map(|_| {
            let v = warp::square_to_uniform_hemisphere(sampler.next_2d());
            v
        })
        .collect::<Vec<Vector3f>>()
    {
        let its = ItsRecord::new(
            wi,
            0.0,
            Point3f::origin(),
            frame.clone(),
            frame.clone(),
            Point2f::origin(),
            Vector3f::zeros(),
            Vector3f::zeros(),
            &bsdf,
            crate::shapes::ShapeRef::Sphere(&dummy_shape),
        );

        let mut bsdf_rec = BsdfRecord::from_its(&its);

        let sampled = bsdf.sample(&mut bsdf_rec, &mut sampler);
        let eval = bsdf.eval(&bsdf_rec);
        let pdf = bsdf.pdf(&bsdf_rec);

        if pdf != 0.0 {
            assert!(abs_diff_eq!(sampled, eval / pdf))
        } else {
            assert_eq!(sampled, Spectrum::zero())
        }

        // println!("sampled : {}", sampled);
        // println!("eval ({}) / pdf ({}) = {}", eval, pdf, eval / pdf);
    }
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;
    use crate::{
        base::{configparsing::ConfigurableUi, spectrum::rgb::RgbSpectrum},
        scene::SceneEdit,
    };
    use std::collections::HashMap;

    impl ConfigurableUi for DiffuseConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::CtxRef,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label("albedo");
                    match &mut self.albedo {
                        TextureConfig::Constant(config) => match &mut config.value {
                            RgbSpectrum::Reflectance { rgb } => {
                                update_parent =
                                    ui.color_edit_button_rgb(&mut rgb.data.0[0]).changed()
                                        || update_parent;
                            }
                            RgbSpectrum::Illuminant { rgb } => {
                                update_parent =
                                    ui.color_edit_button_rgb(&mut rgb.data.0[0]).changed()
                                        || update_parent;
                            }
                        },
                        _ => {
                            ui.label("todo");
                        }
                    }
                });
            });
            update_parent
        }
    }
}
