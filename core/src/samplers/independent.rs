use super::{Sampler, SamplerInterface};
use crate::{
    base::{random::Pcg32, vector::*, ScalarFloat},
    gen_struct_config,
};
use std::{fmt::Debug, ops::Range};

/**
 *  An independent sampler that returns uniformly distributed random numbers in [0,1)
 *  All samples are i.i.d (independent and idemtically distributied). The sampler uses
 *  the PCG32 random number generator.
 */
#[derive(Clone, Debug)]
pub struct IndependentSampler {
    rng: Pcg32,
    seed: u64,
    samples_per_pixel: usize,
    samples_per_progression: usize,
}

gen_struct_config!(IndependentSamplerConfig for IndependentSampler, {
    seed: u64 = 0,
    samples_per_pixel: usize = 128,
    samples_per_progression: usize = 32,
});

impl From<IndependentSamplerConfig> for IndependentSampler {
    /// Creates a new independent sampler from a seed value
    fn from(mut config: IndependentSamplerConfig) -> Self {
        // The special value of 0 indicates the max sample count
        if config.samples_per_progression > config.samples_per_pixel {
            warn!("samples_per_progression can't be larger than samples_per_pixel : clamping to the samples_per_pixel");
            config.samples_per_progression = config.samples_per_pixel;
        }

        IndependentSampler {
            rng: Pcg32::from(config.seed),
            seed: config.seed,
            samples_per_pixel: config.samples_per_pixel,
            samples_per_progression: config.samples_per_progression,
        }
    }
}

impl SamplerInterface for IndependentSampler {
    fn next(&mut self) -> ScalarFloat {
        self.rng.gen::<ScalarFloat>()
    }

    fn next_2d(&mut self) -> Vector2f {
        Vector2f::new(self.rng.gen::<ScalarFloat>(), self.rng.gen::<ScalarFloat>())
    }

    fn seed(&self) -> u64 {
        self.seed
    }

    fn samples_per_pixel(&self) -> usize {
        self.samples_per_pixel
    }

    fn set_samples_per_pixel(&mut self, spp: usize) {
        self.samples_per_pixel = spp;
    }

    /// Returns the configured samples per pixel
    fn samples_per_progression(&self) -> usize {
        self.samples_per_progression
    }

    /// Sets the samples per pixel to the specified value
    fn set_samples_per_progression(&mut self, samples_per_progression: usize) {
        if samples_per_progression > self.samples_per_pixel {
            warn!("Can't set a higher samples per progression than total sample count! Setting maximum value.");
            self.samples_per_progression = self.samples_per_pixel;
        } else {
            self.samples_per_progression = samples_per_progression;
        }
    }

    fn in_range(&mut self, range: Range<usize>) -> usize {
        self.rng.in_range(range)
    }

    fn clone_with(&self, seed: u64) -> Sampler {
        IndependentSampler {
            rng: Pcg32::from(seed + self.seed),
            seed,
            samples_per_pixel: self.samples_per_pixel,
            samples_per_progression: self.samples_per_progression,
        }
        .into()
    }
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;
    use crate::{
        base::configparsing::{
            ui::{update_on_drag_or_lost_focus, ConfigurableUi, UpdateWith},
            Configurable, TnkiConfigId,
        },
        scene::{Scene, SceneEdit},
    };
    use std::collections::HashMap;

    impl UpdateWith<IndependentSamplerConfig> for IndependentSampler {}

    impl ConfigurableUi for IndependentSamplerConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut should_update = false;

            ui.vertical_centered_justified(|ui| {
                ui.horizontal(|ui| {
                    ui.label("sample count");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.samples_per_pixel)
                                .clamp_range(1..=usize::MAX)
                                .speed(1),
                        ),
                        &mut should_update,
                    )
                });

                ui.horizontal(|ui| {
                    ui.label("samples per progression");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.samples_per_progression)
                                .clamp_range(1..=self.samples_per_pixel)
                                .speed(1),
                        ),
                        &mut should_update,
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
                        &mut should_update,
                    );
                });
            });

            // Needed as the clamping only happens if the value is changed
            if self.samples_per_progression > self.samples_per_pixel {
                self.samples_per_progression = self.samples_per_pixel;
                should_update = true;
            }

            if should_update {
                let new_config = self.clone();
                scene_edits.insert(
                    new_config.id(),
                    Box::new(move |scene: &mut Scene| scene.replace_sampler(new_config.into())),
                );
            }

            false
        }
    }
}
