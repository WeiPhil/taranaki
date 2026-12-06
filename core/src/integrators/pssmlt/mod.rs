pub mod pssmltsampler;

use num_traits::Zero;
pub use pssmltsampler::PssmltSampler;

use std::sync::Arc;

use crossbeam_channel::Sender;
use rayon::prelude::*;

use crate::{
    base::{
        pathsampling::{pathsplat::PathSplat, PathSplatVec},
        pmf::Pmf,
        random::Pcg32,
        ray::Ray,
        spectrum::Spectrum,
        vector::{Point2f, Vector2f},
        Float, Int, ScalarFloat, UInt, UInt64,
    },
    film::{AovDescription, Film, FilmBlock},
    gen_struct_config,
    integrators::{
        pssmltsampler::PssmltSamplerConfig, IntegratorInterface, PathIntegratorConfig,
        SamplingIntegrator, SamplingIntegratorConfig, SamplingIntegratorInterface,
    },
    renderjob::{ProgressReport, RenderError, RenderJob, RenderSuccess},
    samplers::{Sampler, SamplerInterface},
    scene::Scene,
    sensors::SensorInterface,
};

#[derive(Debug, Clone)]
pub struct PssmltIntegrator {
    nested_integrator: SamplingIntegrator,
    luminance_samples: UInt,
    parallel_chains: usize,
    large_step_probability: ScalarFloat,
    sigma: ScalarFloat,
}

gen_struct_config!(PssmltIntegratorConfig for PssmltIntegrator, {
    max_depth : Int = -1,
    #[serde(alias = "num_bootstrap_samples")]
    luminance_samples : UInt = 100000,
    #[serde(alias = "num_chains")]
    parallel_chains : usize = 1000,
    large_step_probability : ScalarFloat = 0.3,
    sigma : ScalarFloat = 0.01,
    nested_integrator: SamplingIntegratorConfig = SamplingIntegratorConfig::PathIntegrator(PathIntegratorConfig::default()),
});

impl From<PssmltIntegratorConfig> for PssmltIntegrator {
    fn from(config: PssmltIntegratorConfig) -> PssmltIntegrator {
        PssmltIntegrator {
            nested_integrator: config.nested_integrator.into(),
            luminance_samples: config.luminance_samples,
            parallel_chains: config.parallel_chains,
            large_step_probability: config.large_step_probability,
            sigma: config.sigma,
        }
    }
}

impl PssmltIntegrator {
    fn sample_path_splat(&self, scene: &Scene, sampler: &mut Sampler, film: &Film) -> PathSplat {
        let min_xy = film.sampling_bounds().min.cast::<Float>();
        let max_xy = film.sampling_bounds().max.cast::<Float>();

        let sample_xy = sampler.next_2d();

        let pixel_pos = Point2f::from(
            (Vector2f::repeat(1.0) - sample_xy).component_mul(&min_xy.coords)
                + sample_xy.component_mul(&max_xy.coords),
        );

        let (mut ray, ray_weight) = scene.sensor.sample_ray(pixel_pos, sampler);

        let radiance_estimate = self.sample_nested(&mut ray, scene, sampler);

        let xyz_radiance = {
            #[cfg(feature = "spectral")]
            {
                (radiance_estimate * ray_weight).to_xyz(&ray.wavelengths)
            }
            #[cfg(feature = "rgb")]
            {
                (radiance_estimate * ray_weight).to_xyz()
            }
        };
        PathSplat(pixel_pos, xyz_radiance)
    }

    fn sample_path_splat_into(
        &self,
        path_splats: &mut PathSplatVec,
        scene: &Scene,
        sampler: &mut Sampler,
        film: &Film,
    ) {
        path_splats.clear();
        let path_splat = self.sample_path_splat(scene, sampler, film);
        path_splats.append(path_splat);
        path_splats.normalise();
    }

    fn sample_nested(&self, ray: &mut Ray, scene: &Scene, sampler: &mut Sampler) -> Spectrum {
        let (radiance, aovs) = self.nested_integrator.sample(ray, scene, sampler);
        assert!(aovs.is_none(), "AoVs for PSSMLT are not supported yet");
        radiance
    }
}

macro_rules! as_pssmlt_sampler_call {
    ($sampler:expr,$function:ident($($opt:expr),*)) => {
        if let Sampler::PssmltSampler(pssmlt_sampler) = &mut $sampler {
            pssmlt_sampler.$function($($opt),*);
        } else {
            unreachable!()
        }
    };
}

impl IntegratorInterface for PssmltIntegrator {
    fn render(
        &self,
        render_job: &RenderJob,
        progress_sender: Option<&Sender<ProgressReport>>,
    ) -> Result<RenderSuccess, RenderError> {
        let scene = render_job.scene();
        let film = render_job.film();
        let samples_per_pixel = scene.sampler.samples_per_pixel();
        let base_seed = scene.sampler.seed();

        // Approximate percentage progress per block (This is approximate as some chains might do more work than others)
        let base_block_progress = 1.0 / (self.parallel_chains as f32);

        let luminance_values = Arc::new(
            (0..self.luminance_samples)
                .into_par_iter()
                .map(|seed| {
                    let mut sampler = Sampler::PssmltSampler(
                        PssmltSamplerConfig::new(
                            base_seed + seed as u64,
                            self.sigma,
                            self.large_step_probability,
                        )
                        .into(),
                    );

                    self.sample_path_splat(scene, &mut sampler, film).1.y
                })
                .collect::<Vec<Float>>(),
        );

        let mut luminance_dist = Pmf::new(self.luminance_samples as usize);
        let mut mean_seed_path_luminance = Float::from(0.0);
        for luminance in luminance_values.iter().copied() {
            luminance_dist.add_value(luminance);
            mean_seed_path_luminance += luminance;
        }
        luminance_dist.normalize();
        mean_seed_path_luminance /= self.luminance_samples as ScalarFloat;

        let num_total_mutations =
            samples_per_pixel as UInt64 * film.sampling_bounds().volume() as UInt64;

        let parallel_chains = self.parallel_chains as UInt64;

        let result = (0..parallel_chains)
            .into_par_iter()
            .try_for_each(|chain_idx| {
                let num_chain_mutations = ((chain_idx + 1) * num_total_mutations / parallel_chains)
                    .min(num_total_mutations)
                    - chain_idx * num_total_mutations / parallel_chains;

                let mut film_block = FilmBlock::new(
                    film,
                    film.bounds().clone(),
                    film.sampling_bounds().clone(),
                    None,
                );

                // In the unidirectional case this will always just contain a single element
                let mut current = PathSplatVec::new();
                let mut proposed = PathSplatVec::new();

                let thread_id = std::thread::current().id();

                progress_sender.map(|sender| {
                    // We assume an unbounded channel hence send never blocks
                    sender.send(ProgressReport::StartBlock((
                        film_block.bounds().clone(),
                        std::thread::current().id(),
                    )))
                });

                let mut rng = Pcg32::from(base_seed + self.luminance_samples as u64 + chain_idx);

                let seed = luminance_dist.sample(rng.gen::<Float>());

                let mut sampler = Sampler::PssmltSampler(
                    PssmltSamplerConfig::new(
                        base_seed + seed as u64,
                        self.sigma,
                        self.large_step_probability,
                    )
                    .into(),
                );

                self.sample_path_splat_into(&mut current, scene, &mut sampler, film);

                // Sanity check : the seed's luminance should be equal to the first generated sample
                debug_assert_eq!(luminance_values[seed], current.luminance());

                let mut current_weight;
                let mut proposed_weight;
                let mut cumulative_weight = Float::from(0.0);

                for _ in 0..num_chain_mutations {
                    as_pssmlt_sampler_call!(sampler, next_iteration());

                    self.sample_path_splat_into(&mut proposed, scene, &mut sampler, film);

                    let mut accept = (proposed.luminance() / current.luminance()).min(1.0);

                    if !proposed.luminance().is_finite() || proposed.luminance() < 0.0 {
                        warn!(
                            "Got invalid radiance value : {:?}, discarding sample",
                            proposed.luminance()
                        );
                        accept = Float::from(0.0);
                    }

                    if accept > 0.0 {
                        // Using the expectated-value technique for estimation
                        current_weight = 1.0 - accept;
                        proposed_weight = accept;
                    } else {
                        current_weight = Float::from(1.0);
                        proposed_weight = Float::from(0.0);
                    }

                    cumulative_weight += current_weight;

                    if rng.gen::<ScalarFloat>() < accept {
                        for current_splat in current.iter() {
                            let value = current_splat.xyz() * cumulative_weight;
                            if !cumulative_weight.is_zero() {
                                film_block.add_sample(*current_splat.pixel_pos(), value, 1.0, None)
                            }
                        }
                        cumulative_weight = proposed_weight;
                        std::mem::swap(&mut proposed, &mut current);

                        as_pssmlt_sampler_call!(sampler, accept());
                    } else {
                        for proposed_splat in proposed.iter() {
                            let value = proposed_splat.xyz() * proposed_weight;
                            if !proposed_weight.is_zero() {
                                film_block.add_sample(*proposed_splat.pixel_pos(), value, 1.0, None)
                            }
                        }

                        as_pssmlt_sampler_call!(sampler, reject());
                    }

                    if render_job.interrupted() {
                        // A last signal to wake up the receiving end
                        progress_sender
                            .map(|sender| sender.send(ProgressReport::EndBlock((0.0, thread_id))));

                        return Err(RenderError::Interrupted);
                    }
                }

                // Perform the last splat
                for current_splat in current.iter() {
                    let value = current_splat.xyz() * cumulative_weight;
                    if !cumulative_weight.is_zero() {
                        film_block.add_sample(*current_splat.pixel_pos(), value, 1.0, None)
                    }
                }

                let block_progress = if film_block.is_preview_block() {
                    0.0
                } else {
                    base_block_progress
                };

                scene
                    .sensor
                    .film()
                    .merge_mlt_film_block(film_block, mean_seed_path_luminance);

                // Send progress confirmation
                progress_sender.map(|sender| {
                    sender.send(ProgressReport::EndBlock((block_progress, thread_id)))
                });

                Ok(())
            });

        progress_sender.map(|sender| sender.send(ProgressReport::RenderEnd));
        if let Err(RenderError::Interrupted) = result {
            if !render_job.preview_mode() {
                warn!("Received interrupt signal : render incomplete.");
            }
            Err(RenderError::Interrupted)
        } else {
            Ok(RenderSuccess)
        }
    }

    fn aov_descriptions(&self) -> Option<Vec<AovDescription>> {
        None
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

    impl UpdateWith<PssmltIntegratorConfig> for PssmltIntegrator {}

    impl ConfigurableUi for PssmltIntegratorConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::Context,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.horizontal(|ui| {
                ui.label("luminance samples");
                update_on_drag_or_lost_focus(
                    ui.add(
                        egui::DragValue::new(&mut self.luminance_samples)
                            .clamp_range(1..=Int::MAX)
                            .speed(1),
                    ),
                    &mut update_parent,
                );
            });

            ui.horizontal(|ui| {
                ui.label("parallel chains");
                update_on_drag_or_lost_focus(
                    ui.add(
                        egui::DragValue::new(&mut self.parallel_chains)
                            .clamp_range(1..=usize::MAX)
                            .speed(1),
                    ),
                    &mut update_parent,
                );
            });

            ui.horizontal(|ui| {
                ui.label("sigma");
                update_on_drag_or_lost_focus(
                    ui.add(
                        egui::DragValue::new(&mut self.sigma)
                            .clamp_range(0.0..=ScalarFloat::MAX)
                            .speed(0.05),
                    ),
                    &mut update_parent,
                );
            });

            ui.horizontal(|ui| {
                ui.label("large step probability");
                update_on_drag_or_lost_focus(
                    ui.add(
                        egui::DragValue::new(&mut self.large_step_probability)
                            .clamp_range(0.0..=1.0)
                            .speed(0.05),
                    ),
                    &mut update_parent,
                );
            });

            ui.group(|ui| {
                ui.colored_label(
                    egui::Color32::from_rgb(100, 150, 250),
                    "\tnested integrator",
                );
                ui.add_space(-4.0);
                ui.separator();
                if self.nested_integrator.configurable_ui(ui, ctx, scene_edits) {
                    update_parent = true;
                }
            });

            update_parent
        }
    }
}
