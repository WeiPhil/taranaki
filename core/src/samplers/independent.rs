use super::{Sampler, SamplerInterface};
use crate::{
    base::{random::Pcg32, vector::*, Float},
    gen_struct_config,
};
use std::{fmt::Debug, ops::Range};

/**
 *  An independent sampler that returns uniformly distributed random numbers in [0,1)
 *  All samples are i.i.d (independent and idemtically distributied). The sampler uses
 *  the PCG32 random number generator.
 */
#[derive(Clone)]
pub struct Independent {
    rng: Pcg32,
    seed: u64,
    sample_count: usize,
    samples_per_progression: usize,
}

gen_struct_config!(IndependentConfig for Independent, {
    seed: u64 where "default_seed" = 0,
    sample_count: usize where "default_sample_count" = 128,
    samples_per_progression: usize where "default_samples_per_progression" = 32,
});

impl Independent {
    /// Creates a new independent sampler from a seed value
    pub fn new(mut config: IndependentConfig) -> Self {
        // The special value of 0 indicates the max sample count
        if config.samples_per_progression > config.sample_count {
            warn!("samples_per_progression can't be larger than sample_count : clamping to the sample_count");
            config.samples_per_progression = config.sample_count;
        }

        Independent {
            rng: Pcg32::from(config.seed),
            seed: config.seed,
            sample_count: config.sample_count,
            samples_per_progression: config.samples_per_progression,
        }
    }
}

impl SamplerInterface for Independent {
    fn next(&mut self) -> Float {
        self.rng.gen::<Float>()
    }

    fn next_2d(&mut self) -> Vector2f {
        Vector2f::new(self.rng.gen::<Float>(), self.rng.gen::<Float>())
    }

    fn sample_count(&self) -> usize {
        self.sample_count
    }

    fn set_sample_count(&mut self, spp: usize) {
        self.sample_count = spp;
    }

    /// Returns the configured samples per pixel
    fn samples_per_progression(&self) -> usize {
        self.samples_per_progression
    }

    /// Sets the samples per pixel to the specified value
    fn set_samples_per_progression(&mut self, samples_per_progression: usize) {
        if samples_per_progression > self.sample_count {
            warn!("Can't set a higher samples per progression than total sample count! Setting maximum value.");
            self.samples_per_progression = self.sample_count;
        } else {
            self.samples_per_progression = samples_per_progression;
        }
    }

    fn in_range(&mut self, range: Range<usize>) -> usize {
        self.rng.in_range(range)
    }

    fn clone_with(&self, seed: u64) -> Sampler {
        Independent {
            rng: Pcg32::from(seed + self.seed),
            seed,
            sample_count: self.sample_count,
            samples_per_progression: self.samples_per_progression,
        }
        .into()
    }
}

impl Debug for Independent {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        fmt.debug_struct("Sampler::Independent ")
            .field("seed", &self.seed)
            .field("sample_count", &self.sample_count)
            .finish()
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

    impl ConfigurableUi for IndependentConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::CtxRef,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.vertical_centered_justified(|ui| {
                ui.horizontal(|ui| {
                    ui.label("sample count");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.sample_count)
                                .clamp_range(1..=usize::MAX)
                                .speed(1),
                        ),
                        &mut update_parent,
                    )
                });

                ui.horizontal(|ui| {
                    ui.label("samples per progression");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.samples_per_progression)
                                .clamp_range(1..=self.sample_count)
                                .speed(1),
                        ),
                        &mut update_parent,
                    );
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

            // Needed as the clamping only happens if the value is changed
            if self.samples_per_progression > self.sample_count {
                self.samples_per_progression = self.sample_count;
                update_parent = true;
            }

            update_parent
        }
    }
}
