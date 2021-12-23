pub mod homogeneous;

use crate::{
    base::{
        configparsing::{Configurable, TnkiConfigId},
        ray::Ray,
        records::{ItsRecord, MediumRecord},
        spectrum::Spectrum,
        vector::Point3f,
        Float,
    },
    gen_enum_config,
    phases::PhaseFunction,
    samplers::Sampler,
};

use self::homogeneous::*;

#[enum_dispatch(MediumInterface)]
#[derive(Debug, Clone)]
pub enum Medium {
    Homogeneous(Homogeneous),
}

#[derive(Debug, Clone)]
pub enum MediumRef<'medium> {
    Homogeneous(&'medium Homogeneous),
}

gen_enum_config!(MediumConfig for Medium, {
    Homogeneous as "homogeneous" : HomogeneousConfig,
});

impl Default for MediumConfig {
    fn default() -> Self {
        MediumConfig::Homogeneous(HomogeneousConfig::default())
    }
}

pub enum SampledDistance<'a> {
    // For a sampled distance in a medium we return the associated medium record
    InMedium(MediumRecord<'a>),
    // If we did not sample the medium we return the probability of sampling the surface
    // and the transmittance
    OnSurface((Float, Spectrum)),
}

#[enum_dispatch]
pub trait MediumInterface {
    /// Returns a reference to the phase function associated with this medium
    fn phase_function(&self) -> &PhaseFunction;

    /// Returns a mutable reference to the phase function associated with this medium
    fn phase_function_mut(&mut self) -> &mut PhaseFunction;

    /// Samples the next medium interaction or return the weighted transmittance of the
    /// next surface point
    fn sample_distance(
        &self,
        ray: &Ray,
        next_surface: &Point3f,
        sampler: &mut Sampler,
        medium_entry_its: &ItsRecord,
    ) -> SampledDistance;

    /// Evaluates the transmittance between the two given locations assuming they are inside the current medium
    fn eval_transmittance(
        &self,
        from: &Point3f,
        to: &Point3f,
        medium_entry_its: &ItsRecord,
    ) -> Spectrum;
}

// TODO : use enum dispatch when deref is stabilised
impl<'medium> MediumInterface for MediumRef<'medium> {
    fn phase_function(&self) -> &PhaseFunction {
        match self {
            MediumRef::Homogeneous(medium) => medium.phase_function(),
        }
    }

    fn phase_function_mut(&mut self) -> &mut PhaseFunction {
        panic!("No mutable access from a MediumRef");
    }

    fn sample_distance(
        &self,
        ray: &Ray,
        next_surface: &Point3f,
        sampler: &mut Sampler,
        entry_its: &ItsRecord,
    ) -> SampledDistance {
        match self {
            MediumRef::Homogeneous(medium) => {
                medium.sample_distance(ray, next_surface, sampler, entry_its)
            }
        }
    }

    fn eval_transmittance(
        &self,
        from: &Point3f,
        to: &Point3f,
        medium_entry_its: &ItsRecord,
    ) -> Spectrum {
        match self {
            MediumRef::Homogeneous(medium) => medium.eval_transmittance(from, to, medium_entry_its),
        }
    }
}

impl Configurable for MediumConfig {
    fn id(&self) -> TnkiConfigId {
        match &self {
            MediumConfig::Homogeneous(config) => config.id(),
        }
    }
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;

    use crate::{base::configparsing::ui::ConfigurableUi, scene::SceneEdit};

    use std::collections::HashMap;

    impl ConfigurableUi for MediumConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;
            ui.vertical_centered_justified(|ui| {
                match self {
                    MediumConfig::Homogeneous(config) => {
                        egui::CollapsingHeader::new("Homogeneous Volume")
                            .id_source(config.id())
                            .show(ui, |ui| {
                                if config.configurable_ui(ui, ctx, scene_edits) {
                                    update_parent = true;
                                }
                            });
                    }
                };
            });

            update_parent
        }
    }
}
