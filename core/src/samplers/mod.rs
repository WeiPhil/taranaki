pub mod independent;

pub use self::independent::*;

use crate::{
    base::{
        configparsing::{Configurable, TnkiConfigId},
        vector::*,
        Float,
    },
    gen_enum_config,
};
use std::{fmt::Debug, ops::Range};

/// A generic Bsdf enum to store concrete types that implement the BsdfPlugin trait
#[enum_dispatch(SamplerPlugin)]
#[derive(Clone, Debug)]
pub enum Sampler {
    Independent(Independent),
}

gen_enum_config!(SamplerConfig for Sampler, {
    Independent as "independent" : IndependentConfig,
});

#[enum_dispatch]
pub trait SamplerPlugin {
    /// Samples a uniform random number in [0,1) from the underlying sampler
    fn next(&mut self) -> Float;

    /// Samples a vector of two uniform random number in [0,1) from the underlying sampler
    fn next_2d(&mut self) -> Vector2f;

    /// Samples a random index in the specified range
    fn in_range(&mut self, range: Range<usize>) -> usize;

    /// Returns the configured number of samples per pixels
    fn sample_count(&self) -> usize;

    /// Sets the samples per pixel to the specified value
    fn set_sample_count(&mut self, spp: usize);

    /// Returns the configured samples per pixel
    fn samples_per_progression(&self) -> usize;

    /// Sets the samples per pixel to the specified value
    fn set_samples_per_progression(&mut self, samples_per_progression: usize);

    /// Returns a clone of that sampler with a specific seed
    fn clone_with(&self, seed: u64) -> Sampler;
}

impl Configurable for SamplerConfig {
    fn id(&self) -> TnkiConfigId {
        match &self {
            SamplerConfig::Independent(config) => config.id(),
        }
    }
}

#[cfg(feature = "gui")]
mod gui {

    #[derive(PartialEq, Clone)]
    enum SamplerType {
        Independent,
    }

    use super::*;

    use crate::{
        base::configparsing::ui::ConfigurableUi,
        scene::{Scene, SceneEdit},
    };

    use std::collections::HashMap;

    impl ConfigurableUi for SamplerConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut new_config_tuple = None;

            ui.set_width(ui.available_width());
            ui.vertical_centered_justified(|ui| {
                let _sampler_initial_type;
                match self {
                    SamplerConfig::Independent(config) => {
                        _sampler_initial_type = SamplerType::Independent;
                        egui::CollapsingHeader::new("Independent Sampler")
                            .default_open(true)
                            .id_source(config.id())
                            .show(ui, |ui| {
                                if config.configurable_ui(ui, ctx, scene_edits) {
                                    new_config_tuple = Some((
                                        SamplerConfig::Independent(config.clone()),
                                        config.id(),
                                    ));
                                }
                            });
                    }
                };

                // Place holder when more than one sampler are available
                // let mut sampler_replace = sampler_initial_type.clone();

                // egui::ComboBox::from_id_source(format!("combobox : {:?}", self.id()))
                //     .selected_text("Replace Sampler")
                //     .width(145.0)
                //     .show_ui(ui, |ui| {
                //         ui.selectable_value(
                //             &mut sampler_replace,
                //             IntegratorType::Path,
                //             "Independent",
                //         );
                //     });

                // if sampler_replace != sampler_initial_type {
                //     let new_default_integrator = match sampler_replace {
                //         IntegratorType::Path => {
                //             SamplingIntegratorConfig::Path(PathIntegratorConfig::default())
                //         }
                //     };
                //     new_config_tuple = Some((new_default_integrator.clone(), self.id()));
                //     *self = new_default_integrator;
                // }
            });

            if let Some((new_config, config_id)) = new_config_tuple {
                scene_edits.insert(
                    config_id,
                    Box::new(move |scene: &mut Scene, _id: TnkiConfigId| {
                        if let Err(message) = scene.replace_sampler(new_config) {
                            error!("{}", message);
                        }
                    }),
                );
            }
            false
        }
    }
}
