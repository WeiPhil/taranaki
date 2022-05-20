use super::SamplingIntegratorInterface;
use crate::{
    base::{
        ray::{Ray, ShadowRay},
        spectrum::{Spectrum, Zero},
        warp, ScalarFloat,
    },
    film::aov::AovData,
    gen_struct_config,
    samplers::{Sampler, SamplerInterface},
    scene::Scene,
    textures::{ConstantSpectrum, ConstantSpectrumConfig, TextureInterface},
};

/// A simple ambiant occlusion integrator with a configurable albedo.
#[derive(Debug, Clone)]
pub struct AoIntegrator {
    albedo: ConstantSpectrum,
}

gen_struct_config!(AoIntegratorConfig for AoIntegrator,{
    albedo : ConstantSpectrumConfig = ConstantSpectrumConfig::default()
});

impl From<AoIntegratorConfig> for AoIntegrator {
    fn from(config: AoIntegratorConfig) -> AoIntegrator {
        AoIntegrator {
            albedo: config.albedo.into(),
        }
    }
}

impl SamplingIntegratorInterface for AoIntegrator {
    fn sample(
        &self,
        ray: &mut Ray,
        scene: &Scene,
        sampler: &mut Sampler,
    ) -> (Spectrum, Option<Vec<AovData>>) {
        if let Some(its) = scene.ray_intersect(ray) {
            let shadow_ray = ShadowRay::new(
                its.pos,
                its.sh_frame
                    .to_world(&warp::square_to_cosine_hemisphere(sampler.next_2d())),
                ScalarFloat::MAX.into(),
            );
            if !scene.shadow_ray_intersect(&shadow_ray) {
                return (self.albedo.eval(&its), None);
            }
        }
        (Spectrum::zero(), None)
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

    impl UpdateWith<AoIntegratorConfig> for AoIntegrator {}

    impl ConfigurableUi for AoIntegratorConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::Context,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.vertical_centered_justified(|ui| {
                if self.albedo.configurable_ui(ui, ctx, scene_edits) {
                    update_parent = true;
                }
            });
            update_parent
        }
    }
}
