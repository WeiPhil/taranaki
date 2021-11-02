use statrs::function::erf::erf_inv;

use super::{Sampler, SamplerInterface};
use crate::{
    base::{random::Pcg32, vector::*, Float, Int, SQRT_2},
    gen_struct_config,
};
use std::{fmt::Debug, ops::Range};

#[derive(Clone, Debug)]
struct PrimarySample {
    pub value: Float,
    last_modif_iter: Int,
    value_backup: Float,
    last_modif_iter_backup: Int,
}

impl Default for PrimarySample {
    fn default() -> Self {
        PrimarySample {
            value: 0.0,
            last_modif_iter: 0,
            value_backup: 0.0,
            last_modif_iter_backup: 0,
        }
    }
}

impl PrimarySample {
    fn backup(&mut self) {
        self.value_backup = self.value;
        self.last_modif_iter_backup = self.last_modif_iter;
    }
    fn restore(&mut self) {
        self.value = self.value_backup;
        self.last_modif_iter = self.last_modif_iter_backup;
    }
}

#[derive(Clone, Debug)]
pub struct MetropolisSampler {
    rng: Pcg32,
    seed: u64,
    mutation_per_pixel: usize,
    sigma: Float,
    large_step_prob: Float,
    stream_count: usize,
    // An infinite dimensional space of random numbers X in [0,1)^inf
    primary_sample_space: Vec<PrimarySample>,
    /// A running counter of the current Metropolis-Hastings iteration index.
    /// Note that iterations with rejected proposals are excluded from this count.
    current_iter: Int,
    large_step: bool,
    /// Index of the last iteration where a successful large step took place.
    last_large_step_iter: Int,
    last_modif_iter: Int,
    stream_idx: usize,
    sample_idx: usize,
}

gen_struct_config!(MetropolisSamplerConfig for MetropolisSampler, {
    seed: u64 where "default_seed" = 0,
    mutation_per_pixel: usize where "default_mutation_per_pixel" = 100,
    sigma : Float where "default_sigma" = 0.1,
    large_step_prob : Float where "default_large_step_prob" = 0.1,
    stream_count: usize where "default_stream_count" = 1,
});

impl MetropolisSampler {
    /// Creates a new independent sampler from a seed value
    pub fn new(config: MetropolisSamplerConfig) -> Self {
        MetropolisSampler {
            rng: Pcg32::from(config.seed),
            seed: config.seed,
            mutation_per_pixel: config.mutation_per_pixel,
            sigma: config.sigma,
            large_step_prob: config.large_step_prob,
            stream_count: config.stream_count,
            primary_sample_space: Vec::new(),
            current_iter: 0,
            large_step: true,
            last_large_step_iter: 0,
            last_modif_iter: 0,
            stream_idx: 0,
            sample_idx: 0,
        }
    }

    pub fn start_iteration(&mut self) {
        self.current_iter += 1;
        self.large_step = self.rng.gen::<Float>() < self.large_step_prob;
    }

    pub fn start_stream(&mut self, idx: usize) {
        self.stream_idx = idx;
        self.sample_idx = 0;
    }

    pub fn accept(&mut self) {
        if self.large_step {
            self.last_large_step_iter = self.current_iter;
        }
    }

    pub fn reject(&mut self) {
        for primary_sample in &mut self.primary_sample_space {
            if primary_sample.last_modif_iter == self.current_iter {
                primary_sample.restore();
            }
        }
        self.current_iter -= 1;
    }

    fn get_next_index(&mut self) -> usize {
        let next_index = self.stream_idx + self.stream_count * self.sample_idx;
        self.sample_idx += 1;
        next_index
    }

    fn ensure_ready(&mut self, idx: usize) {
        // Enlarge the primary_samples vector if necessary and get the primary sample at the queried index
        // Reset the primary sample if a large step took place in the meantime
        // And apply any mutations since the last large step took place
        if idx >= self.primary_sample_space.len() {
            self.primary_sample_space
                .resize(idx + 1, PrimarySample::default());
        }
        let primary_sample = &mut self.primary_sample_space[idx];

        if primary_sample.last_modif_iter < self.last_large_step_iter {
            primary_sample.value = self.rng.gen::<Float>();
            primary_sample.last_modif_iter = self.last_large_step_iter;
        }
        // Backup sample in case the mutation is rejected and apply a large step
        // or the necesary amount of small step mutations
        primary_sample.backup();
        if self.large_step {
            primary_sample.value = self.rng.gen::<Float>();
        } else {
            let small_steps = self.current_iter - primary_sample.last_modif_iter;
            // Generates a normal sample with variance n*sigma^2 (i.e sigma_eff = sqrt(n) * sigma)
            // TODO : check if we can safely use the f64 gen instead of using the two casts
            let normal_sample =
                SQRT_2 * erf_inv((2.0 * self.rng.gen::<Float>() - 1.0) as f64) as Float;
            let sigma_eff = self.sigma * (small_steps as Float).sqrt();
            primary_sample.value += normal_sample * sigma_eff;
            // Wrap value in [0,1) to ensure symmetric transition probabilities
            primary_sample.value -= primary_sample.value.floor();
        }
        primary_sample.last_modif_iter = self.current_iter;
    }
}

impl SamplerInterface for MetropolisSampler {
    fn next(&mut self) -> Float {
        // TODO : rename all index to dim
        let index = self.get_next_index();
        self.ensure_ready(index);
        self.primary_sample_space[index].value
    }

    fn next_2d(&mut self) -> Vector2f {
        Vector2f::new(self.next(), self.next())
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
        MetropolisSampler {
            rng: Pcg32::from(seed + self.seed),
            seed,
            primary_sample_space: Vec::new(),
            current_iter: 0,
            large_step: true,
            last_large_step_iter: 0,
            last_modif_iter: 0,
            stream_idx: 0,
            sample_idx: 0,
            ..*self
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

    impl ConfigurableUi for MetropolisSamplerConfig {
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
                    ui.label("sigma (small step size)");
                    update_on_drag_or_lost_focus(
                        ui.add(egui::DragValue::new(&mut self.sigma).clamp_range(0.0..=1.0)),
                        &mut update_parent,
                    )
                });

                ui.horizontal(|ui| {
                    ui.label("large step probability");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.large_step_prob).clamp_range(0.0..=1.0),
                        ),
                        &mut update_parent,
                    )
                });

                ui.horizontal(|ui| {
                    ui.label("stream count");
                    update_on_drag_or_lost_focus(
                        ui.add(egui::DragValue::new(&mut self.stream_count).clamp_range(1..=3)),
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
