use super::SamplingIntegratorInterface;
use crate::{
    base::{
        ray::Ray,
        spectrum::{Spectrum, Zero},
    },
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
    fn sample(&self, ray: &mut Ray, scene: &Scene, _sampler: &mut Sampler) -> Spectrum {
        if let Some(rec) = scene.ray_intersect(ray) {
            Spectrum::from_slice(rec.sh_frame.n.abs().as_slice())
        } else {
            Spectrum::zero()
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
            _ctx: &egui::CtxRef,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            ui.label("No parameters");
            false
        }
    }
}
