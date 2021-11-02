pub mod pssmlt;

use crate::{
    base::{
        configparsing::{Configurable, TnkiConfigId},
        pmf::Pmf,
        random::Pcg32,
        ray::Ray,
        spectrum::Spectrum,
        vector::Point2f,
        Float,
    },
    film::FilmBlock,
    gen_enum_config,
    renderer::{ProgressData, RenderError, RenderSuccess},
    renderjob::RenderJob,
    samplers::{MetropolisSamplerConfig, Sampler, SamplerInterface},
    scene::Scene,
    sensors::SensorInterface,
};

pub use self::pssmlt::*;

use crossbeam_channel::Sender;
use rayon::iter::{IntoParallelIterator, ParallelIterator};

#[enum_dispatch(MltIntegratorInterface)]
#[derive(Debug, Clone)]
pub enum MltIntegrator {
    Pssmlt(PssmltIntegrator),
}

gen_enum_config!(MltIntegratorConfig for MltIntegrator, {
    Pssmlt as "pssmlt" : PssmltIntegratorConfig,
});

#[enum_dispatch]
pub trait MltIntegratorInterface {
    fn sample(&self, ray: &mut Ray, scene: &Scene, sampler: &mut Sampler) -> Spectrum;
}

impl MltIntegrator {
    pub fn render(
        &self,
        render_job: &RenderJob,
        progress_sender: Option<&Sender<ProgressData>>,
    ) -> Result<RenderSuccess, RenderError> {
        let scene = render_job.scene();
        let film = render_job.film();

        let inv_res = film.inv_resolution;

        let (min_x, min_y) = (
            film.sampling_bounds().min.coords[0] as Float,
            film.sampling_bounds().min.coords[1] as Float,
        );
        let (max_x, max_y) = (
            film.sampling_bounds().max.coords[0] as Float,
            film.sampling_bounds().max.coords[1] as Float,
        );

        // Bootstrap samples
        let n_bootstrap_samples = 32;
        // let bootstrap_weights = vec![0.0; n_bootstrap_samples];

        let bootstrap_weights = (0..n_bootstrap_samples)
            .into_par_iter()
            .map(|seed| {
                let mut sampler =
                    Sampler::Metropolis(MetropolisSamplerConfig::new(seed, 1, 0.1, 0.3, 1).into());

                let sample_x = sampler.next();
                let sample_y = sampler.next();

                let pixel_pos = Point2f::new(
                    (1.0 - sample_x) * min_x + sample_x * max_x,
                    (1.0 - sample_y) * min_y + sample_y * max_y,
                );

                let (mut ray, ray_weight) = scene.sensor.sample_ray(
                    Point2f::from(pixel_pos.coords.component_mul(&inv_res)),
                    &mut sampler,
                );

                let radiance_estimate: Spectrum = self.sample(&mut ray, scene, &mut sampler);

                #[cfg(feature = "spectral")]
                {
                    (radiance_estimate * ray_weight).to_luminance(&ray.wavelengths)
                }
                #[cfg(feature = "rgb")]
                {
                    (radiance_estimate * ray_weight).to_luminance()
                }
            })
            .collect::<Vec<Float>>();

        let mut bootstrap_dist = Pmf::new(n_bootstrap_samples as usize);
        for weight in bootstrap_weights {
            bootstrap_dist.add_value(weight);
        }
        bootstrap_dist.normalize();

        let b = bootstrap_dist.sum() / bootstrap_dist.curr_space_size() as Float;
        let mutation_per_pixels = scene.sampler.sample_count();

        let num_total_mutations = mutation_per_pixels * film.sampling_bounds().volume() as usize;

        let num_chains = 100;

        (0..num_chains).into_par_iter().for_each(|chain_idx| {
            let num_chain_mutations = ((chain_idx + 1) * num_total_mutations / num_chains)
                .min(num_total_mutations)
                - chain_idx * num_total_mutations / num_chains;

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
            let bootstrap_index = bootstrap_dist.sample(rng.gen::<Float>());

            let mut sampler = Sampler::Metropolis(
                MetropolisSamplerConfig::new(
                    bootstrap_index as u64,
                    num_chain_mutations,
                    0.1,
                    0.3,
                    1,
                )
                .into(),
            );

            let sample_x = sampler.next();
            let sample_y = sampler.next();

            let mut current_pixel_pos = Point2f::new(
                (1.0 - sample_x) * min_x + sample_x * max_x,
                (1.0 - sample_y) * min_y + sample_y * max_y,
            );

            let (mut ray, ray_weight) = scene.sensor.sample_ray(
                Point2f::from(current_pixel_pos.coords.component_mul(&inv_res)),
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
                } else {
                    panic!();
                }

                let sample_x = sampler.next();
                let sample_y = sampler.next();

                let proposed_pixel_pos = Point2f::new(
                    (1.0 - sample_x) * min_x + sample_x * max_x,
                    (1.0 - sample_y) * min_y + sample_y * max_y,
                );

                let (mut ray, ray_weight) = scene.sensor.sample_ray(
                    Point2f::from(proposed_pixel_pos.coords.component_mul(&inv_res)),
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
                        proposed_pixel_pos,
                        proposed_weighted_radiance_estimate,
                        accept / proposed_weighted_radiance_estimate.y,
                    );
                }
                film_block.add_sample(
                    current_pixel_pos,
                    current_weighted_radiance_estimate,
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
            }

            scene.sensor.film().merge_film_block(film_block);

            // Send progress confirmation
            progress_sender.map(|sender| {
                sender.send(ProgressData::EndBlock((
                    num_chain_mutations / film.sampling_bounds().volume() as usize,
                    thread_id,
                )))
            });

            // if render_job.should_stop() {
            //     // A last signal to wake up the receiving end
            //     progress_sender.map(|sender| sender.send(ProgressData::EndBlock((0, thread_id))));

            //     warn!("Received interrupt signal : render incomplete.");
            //     return Err(RenderError::Interrupted);
            // }

            // Ok(RenderSuccess)
        });

        // if let Err(RenderError::Interrupted) = result {
        //     Err(RenderError::Interrupted)
        // } else {
        Ok(RenderSuccess)
        // }
    }
}

impl Configurable for MltIntegratorConfig {
    fn id(&self) -> TnkiConfigId {
        match &self {
            MltIntegratorConfig::Pssmlt(config) => config.id(),
        }
    }
}
