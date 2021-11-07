use std::sync::atomic::AtomicU64;

use crossbeam_channel::Sender;
use rayon::prelude::*;

use super::MltIntegratorInterface;

use crate::{
    base::pmf::Pmf,
    base::Float,
    base::{bbox::Bbox2i, ray::Ray, vector::Vector2f, Int, UInt, UInt64},
    base::{random::Pcg32, spectrum::Spectrum, vector::Point2i},
    film::{Film, FilmBlock},
    filters::RecFilterInterface,
    gen_struct_config,
    integrators::{
        PathIntegratorConfig, SamplingIntegrator, SamplingIntegratorConfig,
        SamplingIntegratorInterface,
    },
    renderer::{ProgressData, RenderError, RenderSuccess},
    renderjob::RenderJob,
    samplers::{MetropolisSamplerConfig, Sampler, SamplerInterface},
    scene::Scene,
    sensors::SensorInterface,
};

#[derive(Debug, Clone)]
pub struct PssmltIntegrator {
    nested_integrator: SamplingIntegrator,
    max_depth: Int,
    num_bootstrap_samples: UInt,
    num_chains: UInt,
    mutations_per_pixel: UInt,
    large_step_probability: Float,
    sigma: Float,
}

gen_struct_config!(PssmltIntegratorConfig for PssmltIntegrator, {
    max_depth : Int where "default_max_depth" = -1,
    num_bootstrap_samples : UInt where "default_num_bootstrap_samples" = 100000,
    num_chains : UInt where "default_num_chains" = 1000,
    mutations_per_pixel : UInt where "default_mutations_per_pixel" = 4,
    large_step_probability : Float where "default_large_step_probability" = 0.3,
    sigma : Float where "default_sigma" = 0.01,
    nested_integrator: SamplingIntegratorConfig where "default_nested_integrator" = SamplingIntegratorConfig::Path(PathIntegratorConfig::default()),
});

impl PssmltIntegrator {
    pub fn new(config: PssmltIntegratorConfig) -> PssmltIntegrator {
        PssmltIntegrator {
            nested_integrator: config.nested_integrator.into(),
            max_depth: config.max_depth,
            num_bootstrap_samples: config.num_bootstrap_samples,
            num_chains: config.num_chains,
            mutations_per_pixel: config.mutations_per_pixel,
            large_step_probability: config.large_step_probability,
            sigma: config.sigma,
        }
    }
}

impl MltIntegratorInterface for PssmltIntegrator {
    fn sample(&self, ray: &mut Ray, scene: &Scene, sampler: &mut Sampler) -> Spectrum {
        self.nested_integrator.sample(ray, scene, sampler)
    }

    fn render(
        &self,
        render_job: &RenderJob,
        progress_sender: Option<&Sender<ProgressData>>,
    ) -> Result<RenderSuccess, RenderError> {
        let scene = render_job.scene();
        let film = render_job.film();

        let inv_res = film.inv_resolution;

        let min_xy = film.sampling_bounds().min.cast::<Float>();
        let max_xy = film.sampling_bounds().max.cast::<Float>();

        let bootstrap_weights = (0..self.num_bootstrap_samples)
            .into_par_iter()
            .map(|bootstrap_index| {
                let mut bootstrap_sampler = Sampler::Metropolis(
                    MetropolisSamplerConfig::new(
                        bootstrap_index as u64,
                        self.mutations_per_pixel as usize,
                        self.sigma,
                        self.large_step_probability,
                        1,
                    )
                    .into(),
                );

                let sample_xy = bootstrap_sampler.next_2d();

                let pixel_pos = (Vector2f::repeat(1.0) - sample_xy).component_mul(&min_xy.coords)
                    + sample_xy.component_mul(&max_xy.coords);

                let (mut ray, ray_weight) = scene.sensor.sample_ray(
                    pixel_pos.component_mul(&inv_res).into(),
                    &mut bootstrap_sampler,
                );

                let radiance_estimate: Spectrum =
                    self.sample(&mut ray, scene, &mut bootstrap_sampler);

                #[cfg(feature = "spectral")]
                {
                    (radiance_estimate * ray_weight).to_xyz(&ray.wavelengths).y
                }
                #[cfg(feature = "rgb")]
                {
                    (radiance_estimate * ray_weight).to_xyz().y
                }
            })
            .collect::<Vec<Float>>();

        let mut bootstrap_dist = Pmf::new(self.num_bootstrap_samples as usize);
        for weight in bootstrap_weights {
            bootstrap_dist.add_value(weight);
        }
        bootstrap_dist.normalize();

        assert_eq!(
            bootstrap_dist.curr_space_size(),
            self.num_bootstrap_samples as usize
        );

        let b = bootstrap_dist.sum() / bootstrap_dist.curr_space_size() as Float;

        let num_total_mutations =
            self.mutations_per_pixel as UInt64 * film.sampling_bounds().volume() as UInt64;

        let bias_correction = b / self.mutations_per_pixel as Float;

        let num_total_mutations_test = AtomicU64::new(0);

        let num_chains = self.num_chains as UInt64;

        let result = (0..num_chains).into_par_iter().try_for_each(|chain_idx| {
            let num_chain_mutations = ((chain_idx + 1) * num_total_mutations / num_chains)
                .min(num_total_mutations)
                - chain_idx * num_total_mutations / num_chains;

            num_total_mutations_test
                .fetch_add(num_chain_mutations, std::sync::atomic::Ordering::SeqCst);

            let mut film_block = FilmBlock::new(
                film,
                film.bounds().clone(),
                film.sampling_bounds().clone(),
                None,
            );

            let thread_id = std::thread::current().id();

            progress_sender.map(|sender| {
                // We assume an unbounded channel hence send never blocks
                sender.send(ProgressData::StartBlock((
                    film_block.bounds(),
                    std::thread::current().id(),
                )))
            });

            let mut rng = Pcg32::from(chain_idx as u64);

            let bootstrap_sample = rng.gen::<Float>();
            let bootstrap_index = bootstrap_dist.sample(bootstrap_sample);

            let mut sampler = Sampler::Metropolis(
                MetropolisSamplerConfig::new(
                    bootstrap_index as u64,
                    self.mutations_per_pixel as usize,
                    self.sigma,
                    self.large_step_probability,
                    1,
                )
                .into(),
            );

            let sample_xy = sampler.next_2d();

            let mut current_pixel_pos = (Vector2f::repeat(1.0) - sample_xy)
                .component_mul(&min_xy.coords)
                + sample_xy.component_mul(&max_xy.coords);

            let (mut ray, ray_weight) = scene.sensor.sample_ray(
                current_pixel_pos.component_mul(&inv_res).into(),
                &mut sampler,
            );

            let current_radiance_estimate: Spectrum = self.sample(&mut ray, scene, &mut sampler);

            let mut current_weighted_radiance_estimate = {
                #[cfg(feature = "spectral")]
                {
                    (current_radiance_estimate * ray_weight).to_xyz(&ray.wavelengths)
                }
                #[cfg(feature = "rgb")]
                {
                    (current_radiance_estimate * ray_weight).to_xyz()
                }
            };

            for _ in 0..num_chain_mutations {
                if let Sampler::Metropolis(mlt_sampler) = &mut sampler {
                    mlt_sampler.start_iteration();
                    mlt_sampler.start_stream(0);
                } else {
                    panic!();
                }

                let sample_xy = sampler.next_2d();

                let proposed_pixel_pos = (Vector2f::repeat(1.0) - sample_xy)
                    .component_mul(&min_xy.coords)
                    + sample_xy.component_mul(&max_xy.coords);

                let (mut ray, ray_weight) = scene.sensor.sample_ray(
                    proposed_pixel_pos.component_mul(&inv_res).into(),
                    &mut sampler,
                );

                let proposed_radiance_estimate: Spectrum =
                    self.sample(&mut ray, scene, &mut sampler);

                let proposed_weighted_radiance_estimate = {
                    #[cfg(feature = "spectral")]
                    {
                        (proposed_radiance_estimate * ray_weight).to_xyz(&ray.wavelengths)
                    }
                    #[cfg(feature = "rgb")]
                    {
                        (proposed_radiance_estimate * ray_weight).to_xyz()
                    }
                };

                let accept = (proposed_weighted_radiance_estimate.y
                    / current_weighted_radiance_estimate.y)
                    .min(1.0);

                if accept > 0.0 {
                    film_block.add_sample(
                        proposed_pixel_pos.into(),
                        proposed_weighted_radiance_estimate * bias_correction,
                        accept / proposed_weighted_radiance_estimate.y,
                    );
                }
                film_block.add_sample(
                    current_pixel_pos.into(),
                    current_weighted_radiance_estimate * bias_correction,
                    (1.0 - accept) / current_weighted_radiance_estimate.y,
                );

                if rng.gen::<Float>() < accept {
                    current_pixel_pos = proposed_pixel_pos;
                    current_weighted_radiance_estimate = proposed_weighted_radiance_estimate;
                    if let Sampler::Metropolis(mlt_sampler) = &mut sampler {
                        mlt_sampler.accept();
                    }
                } else {
                    if let Sampler::Metropolis(mlt_sampler) = &mut sampler {
                        mlt_sampler.reject();
                    }
                }

                if render_job.should_stop() {
                    // A last signal to wake up the receiving end
                    progress_sender
                        .map(|sender| sender.send(ProgressData::EndBlock((0, thread_id))));

                    warn!("Received interrupt signal : render incomplete.");
                    return Err(RenderError::Interrupted);
                }
            }

            scene
                .sensor
                .film()
                .merge_weighted_film_block(film_block, 1.0);

            // Send progress confirmation
            progress_sender.map(|sender| {
                sender.send(ProgressData::EndBlock((
                    (scene.sampler.sample_count() as Float / num_chains as Float) as usize,
                    thread_id,
                )))
            });

            Ok(())
        });

        if let Err(RenderError::Interrupted) = result {
            Err(RenderError::Interrupted)
        } else {
            assert_eq!(
                num_total_mutations_test.load(std::sync::atomic::Ordering::SeqCst),
                num_total_mutations
            );
            Ok(RenderSuccess)
        }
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

    impl ConfigurableUi for PssmltIntegratorConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.horizontal(|ui| {
                ui.label("mutations per pixel");
                update_on_drag_or_lost_focus(
                    ui.add(
                        egui::DragValue::new(&mut self.mutations_per_pixel)
                            .clamp_range(1..=Int::MAX)
                            .speed(1),
                    ),
                    &mut update_parent,
                );
            });

            ui.horizontal(|ui| {
                ui.label("num bootstrap samples");
                update_on_drag_or_lost_focus(
                    ui.add(
                        egui::DragValue::new(&mut self.num_bootstrap_samples)
                            .clamp_range(1..=Int::MAX)
                            .speed(1),
                    ),
                    &mut update_parent,
                );
            });

            ui.horizontal(|ui| {
                ui.label("num chains");
                update_on_drag_or_lost_focus(
                    ui.add(
                        egui::DragValue::new(&mut self.num_chains)
                            .clamp_range(1..=Int::MAX)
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
                            .clamp_range(0.0..=Float::MAX)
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
