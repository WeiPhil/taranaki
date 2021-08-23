use super::{Sampler, SamplerInterface};
use crate::{
    base::{random::Pcg32, vector::*, Float},
    gen_struct_config,
};
use std::{fmt::Debug, ops::Range};

#[derive(Clone, Debug)]
pub struct Metropolis {
    rng: Pcg32,
    seed: u64,
    mutation_per_pixel: usize,
}

gen_struct_config!(MetropolisConfig for Metropolis, {
    seed: u64 where "default_seed" = 0,
    mutation_per_pixel: usize where "default_mutation_per_pixel" = 100,
});

impl Metropolis {
    /// Creates a new independent sampler from a seed value
    pub fn new(config: MetropolisConfig) -> Self {
        Metropolis {
            rng: Pcg32::from(config.seed),
            seed: config.seed,
            mutation_per_pixel: config.mutation_per_pixel,
        }
    }
}

impl SamplerInterface for Metropolis {
    fn next(&mut self) -> Float {
        self.rng.gen::<Float>()
    }

    fn next_2d(&mut self) -> Vector2f {
        Vector2f::new(self.rng.gen::<Float>(), self.rng.gen::<Float>())
    }

    fn sample_count(&self) -> usize {
        self.mutation_per_pixel
    }

    fn set_sample_count(&mut self, mutation_per_pixel: usize) {
        self.mutation_per_pixel = mutation_per_pixel;
    }

    fn samples_per_progression(&self) -> usize {
        todo!()
    }

    /// Sets the samples per pixel to the specified value
    fn set_samples_per_progression(&mut self, _samples_per_progression: usize) {
        todo!()
    }

    fn in_range(&mut self, range: Range<usize>) -> usize {
        self.rng.in_range(range)
    }

    fn clone_with(&self, seed: u64) -> Sampler {
        Metropolis {
            rng: Pcg32::from(seed + self.seed),
            seed,
            mutation_per_pixel: self.mutation_per_pixel,
        }
        .into()
    }
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;
    use crate::{
        base::configparsing::{
            ui::{update_on_drag_or_lost_focus, ConfigurableUi},
            TnkiConfigId,
        },
        scene::SceneEdit,
    };
    use std::collections::HashMap;

    impl ConfigurableUi for MetropolisConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::CtxRef,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.vertical_centered_justified(|ui| {
                ui.horizontal(|ui| {
                    ui.label("mutation per pixels");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.mutation_per_pixel)
                                .clamp_range(1..=usize::MAX)
                                .speed(1),
                        ),
                        &mut update_parent,
                    )
                });

                ui.horizontal(|ui| {
                    ui.label("seed")
                        .on_hover_text("The value used to seed the sampler");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.seed)
                                .clamp_range(0..=u64::MAX)
                                .speed(1),
                        ),
                        &mut update_parent,
                    );
                });
            });

            update_parent
        }
    }
}
