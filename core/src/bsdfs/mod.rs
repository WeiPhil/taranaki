pub mod bumpmap;
pub mod conductor;
pub mod dielectric;
pub mod diffuse;
pub mod doublesided;
pub mod iridescent;
pub mod normalmap;
pub mod null;
pub mod roughconductor;
pub mod roughdielectric;
pub mod roughplastic;
pub mod sellmeier;

pub use self::{
    bumpmap::*, conductor::*, dielectric::*, diffuse::*, doublesided::*,
    iridescent::*,
    normalmap::*, null::*, roughconductor::*, roughdielectric::*, roughplastic::*, sellmeier::*,
};

use crate::{
    base::records::{BsdfLobe, BsdfRecord},
    base::{
        configparsing::{Configurable, TnkiConfigId},
        spectrum::{SpectralPdf, Spectrum},
    },
    gen_enum_config,
    samplers::Sampler,
};
use std::fmt::Debug;

/// A generic Bsdf enum to store concrete types that implement the BsdfInterface trait
#[enum_dispatch(BsdfInterface)]
#[derive(Debug, Clone)]
pub enum Bsdf {
    Dielectric(Dielectric),
    RoughDielectric(RoughDielectric),
    Diffuse(Diffuse),
    RoughPlastic(RoughPlastic),
    Conductor(Conductor),
    RoughConductor(RoughConductor),
    Null(Null),
    BumpMap(BumpMap),
    NormalMap(NormalMap),
    DoubleSided(DoubleSided),
    Sellmeier(Sellmeier),
    IridescentConductor(IridescentConductor),
    RoughIridescentConductor(RoughIridescentConductor),
    IridescentDielectric(IridescentDielectric),
    RoughIridescentDielectric(RoughIridescentDielectric),
    MultiIridescentDielectric(MultiIridescentDielectric),
    RoughMultiIridescentDielectric(RoughMultiIridescentDielectric),
}

gen_enum_config!(BsdfConfig for Bsdf, {
    Dielectric as "dielectric" : DielectricConfig,
    RoughDielectric as "roughdielectric" : RoughDielectricConfig,
    Conductor as "conductor" : ConductorConfig,
    Diffuse as "diffuse" : DiffuseConfig,
    RoughPlastic as "roughplastic" : RoughPlasticConfig,
    RoughConductor as "roughconductor" : RoughConductorConfig,
    Null as "null" : NullConfig,
    BumpMap as "bumpmap" : BumpMapConfig,
    NormalMap as "normalmap" : NormalMapConfig,
    DoubleSided as "doublesided" : DoubleSidedConfig,
    Sellmeier as "sellmeier" : SellmeierConfig,
    IridescentConductor as "iridescentconductor" : IridescentConductorConfig,
    RoughIridescentConductor as "roughiridescentconductor" : RoughIridescentConductorConfig,
    IridescentDielectric as "iridescentdielectric" : IridescentDielectricConfig,
    RoughIridescentDielectric as "roughiridescentdielectric" : RoughIridescentDielectricConfig,
    MultiIridescentDielectric as "multiiridescentdielectric" : MultiIridescentDielectricConfig,
    RoughMultiIridescentDielectric as "roughmultiiridescentdielectric" : RoughMultiIridescentDielectricConfig,
});

impl Default for BsdfConfig{
    fn default() -> Self {
        BsdfConfig::Diffuse(DiffuseConfig::default())
    }
}

#[enum_dispatch]
pub trait BsdfInterface {

    /**     
     *  Samples a direction from the BSDF and returns the pdf as a byproduct.
     *  This is usefull when doing multiple importance sampling
     */
    fn sample_and_pdf(
        &self,
        bsdf_rec: &mut BsdfRecord,
        sampler: &mut Sampler,
    ) -> (Spectrum, SpectralPdf);

    /**     
     *  Samples a direction from a BSDF and returns fr/pdf * cos(theta).
     *  (fr : reflection function)
     */
    fn sample(&self, bsdf_rec: &mut BsdfRecord, sampler: &mut Sampler) -> Spectrum{
        // For most bsdfs the overhead of computing the pdf is insignificant and avoids
        // code duplication. However, if needed, sample can still be implemented manually. 
        self.sample_and_pdf(bsdf_rec,sampler).0
    }

    /**     
     *  Evaluates a given set of incoming and outgoing direction for the BSDF
     *  and returns fr * cos(theta).
     */
    fn eval(&self, bsdf_rec: &BsdfRecord) -> Spectrum;

    /**     
     *  Returns the probability density function value for the sampled outgoing direction.
     */
    fn pdf(&self, bsdf_rec: &BsdfRecord) -> SpectralPdf;

    /**     
     *  Returns the samplable components of this BSDF, usefull e.g to avoid sampling the
     *  light hierarchy for dirac distributions or particular queries that only work on
     *  certain types of BSDFs
     */
    fn lobes(&self) -> BsdfLobe;

    /// Returns the unique id of the configuration used to create the bsdf
    fn config_id(&self) -> TnkiConfigId;
}

impl Configurable for BsdfConfig {
    fn id(&self) -> TnkiConfigId {
        match &self {
            BsdfConfig::Dielectric(config) => config.id(),
            BsdfConfig::RoughDielectric(config) => config.id(),
            BsdfConfig::Diffuse(config) => config.id(),
            BsdfConfig::RoughPlastic(config) => config.id(),
            BsdfConfig::Conductor(config) => config.id(),
            BsdfConfig::RoughConductor(config) => config.id(),
            BsdfConfig::Null(config) => config.id(),
            BsdfConfig::BumpMap(config) => config.id(),
            BsdfConfig::NormalMap(config) => config.id(),
            BsdfConfig::DoubleSided(config) => config.id(),
            BsdfConfig::Sellmeier(config) => config.id(),
            BsdfConfig::IridescentConductor(config) => config.id(),
            BsdfConfig::RoughIridescentConductor(config) => config.id(),
            BsdfConfig::IridescentDielectric(config) => config.id(),
            BsdfConfig::RoughIridescentDielectric(config) => config.id(),
            BsdfConfig::MultiIridescentDielectric(config) => config.id(),
            BsdfConfig::RoughMultiIridescentDielectric(config) => config.id(),
        }
    }
}

#[cfg(feature = "gui")]
mod gui {

    #[derive(PartialEq, Clone)]
    enum BsdfType {
        Dielectric,
        RoughDielectric,
        Diffuse,
        RoughPlastic,
        Conductor,
        RoughConductor,
        Null,
        BumpMap,
        NormalMap,
        DoubleSided,
        Sellmeier,
        IridescentConductor,
        RoughIridescentConductor,
        IridescentDielectric,
        RoughIridescentDielectric,
        MultiIridescentDielectric,
        RoughMultiIridescentDielectric,
    }

    use super::*;

    use crate::{
        base::configparsing::ui::ConfigurableUi,
        scene::{Scene, SceneEdit},
    };

    use std::collections::HashMap;

    impl ConfigurableUi for BsdfConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut new_config_tuple = None;

            ui.vertical_centered_justified(|ui| {
                let bsdf_initial_type;

                macro_rules! bsdf_configurable_ui {
                    ($(($bsdfvariant:ident,$bsdfvariantconfig:ident,$bsdfname:expr)),+) => {
                        match self {
                            $(BsdfConfig::$bsdfvariant(config) => {
                                bsdf_initial_type = BsdfType::$bsdfvariant;
                                egui::CollapsingHeader::new($bsdfname)
                                    .default_open(true)
                                    .id_source(config.id())
                                    .show(ui, |ui| {
                                        if config.configurable_ui(ui, ctx, scene_edits) {
                                            new_config_tuple =
                                                Some((BsdfConfig::$bsdfvariant(config.clone()), config.id()));
                                        }
                                    });
                            }),+
                        }

                        let mut bsdf_replace = bsdf_initial_type.clone();

                        egui::ComboBox::from_id_source(format!("combobox : {:?}", self.id()))
                            .selected_text("Replace BSDF")
                            .width(130.0)
                            .show_ui(ui, |ui| {
                                $(ui.selectable_value(&mut bsdf_replace, BsdfType::$bsdfvariant, $bsdfname);)+
                            });

                        if bsdf_replace != bsdf_initial_type {
                            let new_default_bsdf = match bsdf_replace {
                                $(BsdfType::$bsdfvariant => BsdfConfig::$bsdfvariant($bsdfvariantconfig::default())),+
                            };
                            new_config_tuple = Some((new_default_bsdf.clone(), self.id()));
                            *self = new_default_bsdf;
                        }
                    }
                }
                
                // This macro call handles any BSDF change in the gui
                // Make sure your BSDF is added to this list
                bsdf_configurable_ui!(
                    (Dielectric, DielectricConfig, "Dielectric"),
                    (RoughDielectric, RoughDielectricConfig, "Rough Dielectric"),
                    (Diffuse, DiffuseConfig, "Diffuse"),
                    (RoughPlastic, RoughPlasticConfig, "Rough Plastic"),
                    (Conductor, ConductorConfig , "Conductor"),
                    (RoughConductor, RoughConductorConfig, "Rough Conductor"),
                    (Null, NullConfig, "Null"),
                    (BumpMap, BumpMapConfig, "Bump Mapped"),
                    (NormalMap, NormalMapConfig, "Normal Mapped"),
                    (DoubleSided, DoubleSidedConfig, "Double Sided"),
                    (Sellmeier, SellmeierConfig, "Sellmeier"),
                    (IridescentConductor, IridescentConductorConfig, "Iridescent Conductor"),
                    (RoughIridescentConductor, RoughIridescentConductorConfig, "Rough Iridescent Conductor"),
                    (IridescentDielectric, IridescentDielectricConfig, "Iridescent Dielectric"),
                    (RoughIridescentDielectric, RoughIridescentDielectricConfig, "Rough Iridescent Dielectric"),
                    (MultiIridescentDielectric, MultiIridescentDielectricConfig, "Multi Iridescent Dielectric"),
                    (RoughMultiIridescentDielectric, RoughMultiIridescentDielectricConfig, "Rough Multi Iridescent Dielectric")
                );
            });

            if let Some((new_config, config_id)) = new_config_tuple {
                scene_edits.insert(
                    config_id,
                    Box::new(move |scene: &mut Scene, id: TnkiConfigId| {
                        scene.replace_bsdf(id, new_config)
                    }),
                );
            }
            false
        }
    }
}

#[macro_export]
macro_rules! test_sample_equal_eval_over_pdf {
    ($bsdfvariant:ident,$bsdfvariantconfig:expr,$num_samples:expr $(, $epsilon:expr)*) => {
        #[test]
        fn sample_equal_eval_over_pdf() {
            use crate::base::vector::*;
            use crate::base::records::*;
            use crate::base::warp;
            use crate::base::frame::*;
            use crate::bsdfs::*;
            use crate::samplers::*;
            use crate::shapes::*;
            #[cfg(feature="spectral")]
            use crate::base::spectrum::SPECTRUM_SAMPLES;

            use approx::abs_diff_eq;

            #[cfg(feature = "spectral")]
            use crate::base::spectrum::SampledWavelengths;

            let mut sampler = Sampler::Independent(IndependentSamplerConfig::default().into());

            let bsdf: Bsdf = Bsdf::$bsdfvariant(($bsdfvariantconfig).into());
            let dummy_shape: Sphere = SphereConfig::default().into();

            let frame = Frame::from_vector(Normal3f::new(0.0, 1.0, 0.0));

            for wi in (0..$num_samples)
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
                    Vector3f::new(0.0,0.0,1.0),
                    Vector3f::new(1.0,0.0,0.0),
                    &bsdf,
                    crate::shapes::ShapeRef::Sphere(&dummy_shape),
                    #[cfg(feature = "spectral")]
                    {
                        SampledWavelengths::from(500.0)
                    },
                );

                let mut bsdf_rec = BsdfRecord::from_its(&its);

                let sampled = bsdf.sample(&mut bsdf_rec, &mut sampler);
                let eval = bsdf.eval(&bsdf_rec);
                let pdf = bsdf.pdf(&bsdf_rec);

                // println!("sampled : {:?}", sampled);
                // println!("eval ({:?}) / pdf ({:?}) = {:?}", eval, pdf, eval / pdf);
                // println!("sampled : {:?}", sampled);
        

                #[cfg(feature="rgb")]
                {
                    if pdf != 0.0 {
                        assert!(abs_diff_eq!(sampled, eval / pdf $(,epsilon = $epsilon)*))
                    } else {
                        assert_eq!(sampled, Spectrum::from(0.0))
                    }
                }
                #[cfg(feature="spectral")]
                {
                    for channel in 0..SPECTRUM_SAMPLES{
                        if pdf[channel] != 0.0 {
                            assert!(abs_diff_eq!(sampled[channel], eval[channel] / pdf[channel] $(,epsilon = $epsilon)*))
                        } else {
                            assert_eq!(sampled[channel], 0.0)
                        }
                    }
                }
            }
        }
    }
}

#[macro_export]
macro_rules! test_sample_and_pdf_consistent {
    ($bsdfvariant:ident,$bsdfvariantconfig:expr,$num_samples:expr $(, $epsilon:expr)*) => {
        #[test]
        fn sample_and_pdf_consistent() {
            use crate::base::vector::*;
            use crate::base::records::*;
            use crate::base::warp;
            use crate::base::frame::*;
            use crate::bsdfs::*;
            use crate::samplers::*;
            use crate::shapes::*;

            use approx::abs_diff_eq;

            #[cfg(feature = "spectral")]
            use crate::base::spectrum::SampledWavelengths;

            let mut sampler_a = Sampler::Independent(IndependentSamplerConfig::default().into());
            let mut sampler_b = Sampler::Independent(IndependentSamplerConfig::default().into());

            let bsdf: Bsdf = Bsdf::$bsdfvariant(($bsdfvariantconfig).into());
            let dummy_shape: Sphere = SphereConfig::default().into();

            let frame = Frame::from_vector(Normal3f::new(0.0, 1.0, 0.0));

            for (wi_a,wi_b) in (0..$num_samples)
                .map(|_| {
                    let v1 = warp::square_to_uniform_hemisphere(sampler_a.next_2d());
                    let v2 = warp::square_to_uniform_hemisphere(sampler_b.next_2d());
                    (v1,v2)
                })
                .collect::<Vec<(Vector3f,Vector3f)>>()
            {
                assert_eq!(wi_a,wi_b);

                let its = ItsRecord::new(
                    wi_a,
                    0.0,
                    Point3f::origin(),
                    frame.clone(),
                    frame.clone(),
                    Point2f::origin(),
                    Vector3f::new(0.0,0.0,1.0),
                    Vector3f::new(1.0,0.0,0.0),
                    &bsdf,
                    crate::shapes::ShapeRef::Sphere(&dummy_shape),
                    #[cfg(feature = "spectral")]
                    {
                        SampledWavelengths::from(500.0)
                    },
                );

                let mut bsdf_rec = BsdfRecord::from_its(&its);

                let (sample_a,pdf_a) = bsdf.sample_and_pdf(&mut bsdf_rec, &mut sampler_a);

                let mut bsdf_rec = BsdfRecord::from_its(&its);
                let sample_b = bsdf.sample(&mut bsdf_rec, &mut sampler_b);
                let pdf_b = bsdf.pdf(&bsdf_rec);

                // println!("sample_a : {:?}", sample_a);
                // println!("sample_b : {:?}", sample_b);
                // println!("pdf_a : {:?}", pdf_a);
                // println!("pdf_b : {:?}", pdf_b);

                assert!(abs_diff_eq!(sample_a, sample_b $(,epsilon = $epsilon)*));
                assert!(abs_diff_eq!(pdf_a, pdf_b $(,epsilon = $epsilon)*));
            }
        }
    }
}
