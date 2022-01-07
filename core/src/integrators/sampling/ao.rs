use super::SamplingIntegratorInterface;
use crate::base::configparsing::UpdateWith;
use crate::samplers::Sampler;
use crate::{
    base::ray::{Ray, ShadowRay},
    base::{
        spectrum::{Spectrum, Zero},
        warp,
    },
    samplers::SamplerInterface,
    scene::Scene,
};
use crate::{base::INF, gen_struct_config};

#[derive(Debug, Clone)]
pub struct AmbientOcclusionIntegrator;

gen_struct_config!(AmbientOcclusionIntegratorConfig for AmbientOcclusionIntegrator);

impl From<AmbientOcclusionIntegratorConfig> for AmbientOcclusionIntegrator {
    fn from(_config: AmbientOcclusionIntegratorConfig) -> AmbientOcclusionIntegrator {
        AmbientOcclusionIntegrator
    }
}
impl UpdateWith<AmbientOcclusionIntegratorConfig> for AmbientOcclusionIntegrator {}

impl SamplingIntegratorInterface for AmbientOcclusionIntegrator {
    fn sample(&self, ray: &mut Ray, scene: &Scene, sampler: &mut Sampler) -> Spectrum {
        if let Some(its) = scene.ray_intersect(ray) {
            let shadow_ray = ShadowRay::new(
                its.pos,
                its.sh_frame
                    .to_world(&warp::square_to_cosine_hemisphere(sampler.next_2d())),
                INF,
            );
            if !scene.shadow_ray_intersect(&shadow_ray) {
                return Spectrum::from(1.0);
            }
        }
        Spectrum::zero()
    }
}

#[cfg(feature = "gui")]
mod gui {
    use std::collections::HashMap;

    use super::*;
    use crate::{
        base::configparsing::{ui::ConfigurableUi, TnkiConfigId},
        scene::SceneEdit,
    };

    impl ConfigurableUi for AmbientOcclusionIntegratorConfig {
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
