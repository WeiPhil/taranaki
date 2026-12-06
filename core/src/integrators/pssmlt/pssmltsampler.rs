use super::{Sampler, SamplerInterface};
use crate::{
    base::{math::erf_inv, random::Pcg32, vector::*, Float, Int, ScalarFloat, SQRT_2},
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
            value: Float::from(0.0),
            last_modif_iter: 0,
            value_backup: Float::from(0.0),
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
pub struct PssmltSampler {
    rng: Pcg32,
    seed: u64,
    sigma: ScalarFloat,
    large_step_prob: ScalarFloat,
    // An infinite dimensional space of random numbers X in [0,1)^inf
    primary_sample_space: Vec<PrimarySample>,
    /// A running counter of the current Metropolis-Hastings iteration index.
    /// Note that iterations with rejected proposals are excluded from this count.
    current_iter: Int,
    large_step: bool,
    /// Index of the last iteration where a successful large step took place.
    last_large_step_iter: Int,
    sample_idx: usize,
}

gen_struct_config!(PssmltSamplerConfig for PssmltSampler, {
    seed: u64 = 0,
    sigma : ScalarFloat = 0.1,
    large_step_prob : ScalarFloat = 0.1,
});

impl From<PssmltSamplerConfig> for PssmltSampler {
    /// Creates a new independent sampler from a seed value
    fn from(config: PssmltSamplerConfig) -> PssmltSampler {
        PssmltSampler {
            rng: Pcg32::from(config.seed),
            seed: config.seed,
            sigma: config.sigma,
            large_step_prob: config.large_step_prob,
            primary_sample_space: Vec::new(),
            current_iter: 0,
            large_step: true,
            last_large_step_iter: 0,
            sample_idx: 0,
        }
    }
}

impl PssmltSampler {
    /// Resets the sampler for the next iteration
    pub fn next_iteration(&mut self) {
        self.sample_idx = 0;
        self.current_iter += 1;
        self.large_step = self.rng.gen::<ScalarFloat>() < self.large_step_prob;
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

    fn primary_sample_at(&mut self, idx: usize) -> Float {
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
            let rng = self.rng.gen::<Float>();
            let normal_sample = SQRT_2 * erf_inv(2.0 * rng - 1.0);
            let sigma_eff = self.sigma * (small_steps as ScalarFloat).sqrt();
            primary_sample.value += normal_sample * sigma_eff;

            // Wrap value in [0,1) to ensure symmetric transition probabilities
            primary_sample.value = primary_sample.value.rem_euclid(1.0);
            if !primary_sample.value.is_finite() {
                dbg!(rng);
                error!(
                    "Invalid mutated value in sampler! {} ",
                    primary_sample.value,
                );
            }
        }
        primary_sample.last_modif_iter = self.current_iter;

        primary_sample.value
    }
}

impl SamplerInterface for PssmltSampler {
    fn next(&mut self) -> Float {
        let next_sample = self.primary_sample_at(self.sample_idx);
        self.sample_idx += 1;
        next_sample
    }

    fn next_2d(&mut self) -> Vector2f {
        // Ensure execution order
        let sample_1 = self.next();
        let sample_2 = self.next();
        Vector2f::new(sample_1, sample_2)
    }

    fn seed(&self) -> u64 {
        self.seed
    }

    fn samples_per_pixel(&self) -> usize {
        unimplemented!(
            "Use the scene sampler to control the (expected) ammount of mutations per pixel"
        );
    }

    fn set_samples_per_pixel(&mut self, _: usize) {
        unimplemented!(
            "Use the scene sampler to control the (expected) ammount of mutations per pixel"
        );
    }

    fn samples_per_progression(&self) -> usize {
        unimplemented!("The PSSMLT Sampler doesn't allow an arbitrary samples per progression");
    }

    /// Sets the samples per pixel to the specified value
    fn set_samples_per_progression(&mut self, _: usize) {
        unimplemented!("The PSSMLT Sampler doesn't allow an arbitrary samples per progression");
    }

    fn in_range(&mut self, range: Range<usize>) -> usize {
        let sample = range.start
            + ScalarFloat::from((self.next() * (range.end - range.start) as ScalarFloat).floor())
                as usize;

        assert!(sample < range.end);
        assert!(sample >= range.start);
        sample
    }

    fn clone_with(&self, seed: u64) -> Sampler {
        PssmltSampler::from(PssmltSamplerConfig::new(
            seed + self.seed,
            self.sigma,
            self.large_step_prob,
        ))
        .into()

    }
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;
    use crate::{
        base::configparsing::{
            ui::{update_on_drag_or_lost_focus, ConfigurableUi, UpdateWith},
            TnkiConfigId,
        },
        scene::SceneEdit,
    };
    use std::collections::HashMap;

    impl UpdateWith<PssmltSamplerConfig> for PssmltSampler {}

    impl ConfigurableUi for PssmltSamplerConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::Context,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.vertical_centered_justified(|ui| {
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
