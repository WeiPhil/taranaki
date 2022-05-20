use super::SamplingIntegratorInterface;
#[cfg(feature = "spectral")]
use crate::base::spectrum::SpectrumType;
use crate::{
    base::{
        ray::Ray,
        spectrum::{Spectrum, Zero},
    },
    film::aov::AovData,
    gen_struct_config,
    samplers::Sampler,
    scene::Scene,
};

#[derive(Debug, Clone)]
pub struct NormalsIntegrator;

gen_struct_config!(NormalsIntegratorConfig for NormalsIntegrator);

impl From<NormalsIntegratorConfig> for NormalsIntegrator {
    fn from(_config: NormalsIntegratorConfig) -> NormalsIntegrator {
        NormalsIntegrator
    }
}

impl SamplingIntegratorInterface for NormalsIntegrator {
    fn sample(
        &self,
        ray: &mut Ray,
        scene: &Scene,
        _sampler: &mut Sampler,
    ) -> (Spectrum, Option<Vec<AovData>>) {
        if let Some(its) = scene.ray_intersect(ray) {
            #[cfg(feature = "rgb")]
            {
                (
                    Spectrum::from_rgb_slice(its.sh_frame.n.abs().as_slice()),
                    None,
                )
            }
            #[cfg(feature = "spectral")]
            {
                (
                    Spectrum::from_rgb_slice(
                        its.sh_frame.n.abs().as_slice(),
                        &its.wavelengths,
                        SpectrumType::Reflectance,
                    ),
                    None,
                )
            }
        } else {
            (Spectrum::zero(), None)
        }
    }
}

#[cfg(feature = "gui")]
mod gui {
    use std::collections::HashMap;

    use super::*;
    use crate::{
        base::configparsing::{
            ui::{ConfigurableUi, UpdateWith},
            TnkiConfigId,
        },
        scene::SceneEdit,
    };

    impl UpdateWith<NormalsIntegratorConfig> for NormalsIntegrator {}

    impl ConfigurableUi for NormalsIntegratorConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::Context,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            ui.label("No parameters");
            false
        }
    }
}
