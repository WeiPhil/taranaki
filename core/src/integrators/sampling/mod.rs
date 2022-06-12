pub mod ao;
pub mod normals;
pub mod path;
pub mod pathbsdf;
pub mod pathgrad;
pub mod pathnee;
pub mod pathvol;

use crate::{
    base::{ray::Ray, spectrum::Spectrum, vector::Point2f, ScalarFloat, UInt},
    film::{aov::AovData, AovDescription, FilmBlock, FilmBlockGenerator, BLOCK_SIZE},
    gen_enum_config,
    integrators::IntegratorInterface,
    renderjob::{ProgressReport, RenderError, RenderJob, RenderSuccess},
    samplers::{Sampler, SamplerInterface},
    scene::Scene,
    sensors::SensorInterface,
};

#[cfg(feature = "spectral")]
use crate::base::spectrum::Zero;

pub use self::{
    ao::{AoIntegrator, AoIntegratorConfig},
    normals::{NormalsIntegrator, NormalsIntegratorConfig},
    path::{PathIntegrator, PathIntegratorConfig},
    pathbsdf::{PathBsdfIntegrator, PathBsdfIntegratorConfig},
    pathgrad::{PathGradIntegrator, PathGradIntegratorConfig},
    pathnee::{PathNeeIntegrator, PathNeeIntegratorConfig},
    pathvol::{PathVolIntegrator, PathVolIntegratorConfig},
};

use crossbeam_channel::Sender;
use rayon::iter::ParallelIterator;

#[enum_dispatch(SamplingIntegratorInterface)]
#[derive(Debug, Clone)]
pub enum SamplingIntegrator {
    NormalsIntegrator,
    AoIntegrator,
    PathIntegrator,
    PathGradIntegrator,
    PathBsdfIntegrator,
    PathNeeIntegrator,
    PathVolIntegrator,
}

gen_enum_config!(SamplingIntegratorConfig for SamplingIntegrator, {
    NormalsIntegrator as "normals" : NormalsIntegratorConfig,
    AoIntegrator as "ao" : AoIntegratorConfig,
    PathIntegrator as "path" : PathIntegratorConfig,
    PathGradIntegrator as "pathgrad" : PathGradIntegratorConfig,
    PathBsdfIntegrator as "pathbsdf" : PathBsdfIntegratorConfig,
    PathNeeIntegrator as "pathnee" : PathNeeIntegratorConfig,
    PathVolIntegrator as "pathvol" : PathVolIntegratorConfig,
});

impl Default for SamplingIntegratorConfig {
    fn default() -> Self {
        SamplingIntegratorConfig::PathIntegrator(PathIntegratorConfig::default())
    }
}

#[enum_dispatch]
pub trait SamplingIntegratorInterface {
    fn sample(
        &self,
        ray: &mut Ray,
        scene: &Scene,
        sampler: &mut Sampler,
    ) -> (Spectrum, Option<Vec<AovData>>);

    fn aov_descriptions(&self) -> Option<Vec<AovDescription>> {
        None
    }
}

impl SamplingIntegrator {
    fn render_block<'film>(
        &self,
        render_job: &RenderJob,
        mut film_block: FilmBlock<'film>,
        mut sampler: Sampler,
        spp: usize,
    ) -> Result<FilmBlock<'film>, RenderError> {
        let scene = render_job.scene();

        let (x_positions, y_positions) = film_block.pixel_area_iter();
        for y in y_positions {
            for x in x_positions.clone() {
                for _ in 0..spp {
                    let pixel_pos =
                        Point2f::new(x as ScalarFloat, y as ScalarFloat) + sampler.next_2d();

                    let (mut ray, ray_weight) = scene.sensor.sample_ray(pixel_pos, &mut sampler);

                    #[cfg(feature = "spectral")]
                    if ray.wavelength_pdf[0].is_zero() {
                        continue;
                    }

                    let (radiance_estimate, aov_data) = self.sample(&mut ray, scene, &mut sampler);

                    #[cfg(feature = "spectral")]
                    {
                        let weighted_radiance_estimate =
                            (radiance_estimate * ray_weight).to_xyz(&ray.wavelengths);

                        // the ray_weight is simply 1 over the probability of the selected sampled wavelength
                        film_block.add_sample(pixel_pos, weighted_radiance_estimate, 1.0, aov_data);
                    }
                    #[cfg(feature = "rgb")]
                    {
                        let weighted_radiance_estimate = (radiance_estimate * ray_weight).to_xyz();

                        // ray_weight is just one for rgb
                        film_block.add_sample(pixel_pos, weighted_radiance_estimate, 1.0, aov_data);
                    }
                }

                if render_job.interrupted() {
                    return Err(RenderError::Interrupted);
                }
            }
        }

        Ok(film_block)
    }
}

/// Get the number of blocks times max sample count (only suited for progress indication)
fn block_progress_per_spp(total_num_blocks: usize, done_spp: usize, total_spp: usize) -> f32 {
    let num_blocks_samples = (total_num_blocks * total_spp) as f32;

    done_spp as f32 / num_blocks_samples
}

impl IntegratorInterface for SamplingIntegrator {
    fn render(
        &self,
        render_job: &RenderJob,
        progress_sender: Option<&Sender<ProgressReport>>,
    ) -> Result<RenderSuccess, RenderError> {
        let scene = render_job.scene();
        let film = render_job.film();

        let total_spp = scene.sampler.samples_per_pixel();
        let total_num_blocks = film.sampling_bounds().extent().fold(1, |acc, val| {
            acc * ((val as UInt + BLOCK_SIZE - 1) / BLOCK_SIZE)
        }) as usize;

        let mut film_block_generator =
            FilmBlockGenerator::new(film, &scene.sampler, render_job.preview_mode_config());

        let render_block_impl =
            |(film_block, sampler, spp): (FilmBlock, Sampler, usize)| -> Result<(), RenderError> {
                // Send progress info to gui
                let thread_id = std::thread::current().id();
                progress_sender.map(|sender| {
                    // We assume an unbounded channel hence send never blocks
                    sender.send(ProgressReport::StartBlock((
                        film_block.bounds().clone(),
                        thread_id,
                    )))
                });

                // Render a progression for a block
                let rendered_block = self.render_block(render_job, film_block, sampler, spp)?;

                let block_progress = if rendered_block.is_preview_block() {
                    0.0
                } else {
                    block_progress_per_spp(total_num_blocks, spp, total_spp)
                };

                scene.sensor.film().merge_film_block(rendered_block);

                // Send progress confirmation
                progress_sender.map(|sender| {
                    sender.send(ProgressReport::EndBlock((block_progress, thread_id)))
                });

                Ok(())
            };

        // While the interior of the closure is the same for single and multi-threaded, we need
        // to clone the senders for the parralel iterator
        let result = if render_job.is_single_threaded() {
            // Single-Threaded
            Iterator::try_for_each(&mut film_block_generator, render_block_impl)
        } else {
            // Multi-Threaded
            ParallelIterator::try_for_each(film_block_generator, render_block_impl)
        };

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
        match self {
            SamplingIntegrator::NormalsIntegrator(integrator) => integrator.aov_descriptions(),
            SamplingIntegrator::AoIntegrator(integrator) => integrator.aov_descriptions(),
            SamplingIntegrator::PathIntegrator(integrator) => integrator.aov_descriptions(),
            SamplingIntegrator::PathGradIntegrator(integrator) => integrator.aov_descriptions(),
            SamplingIntegrator::PathBsdfIntegrator(integrator) => integrator.aov_descriptions(),
            SamplingIntegrator::PathNeeIntegrator(integrator) => integrator.aov_descriptions(),
            SamplingIntegrator::PathVolIntegrator(integrator) => integrator.aov_descriptions(),
        }
    }
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;

    use crate::{
        base::configparsing::{ui::ConfigurableUi, TnkiConfigId},
        scene::SceneEdit,
    };

    use std::collections::HashMap;

    impl ConfigurableUi for SamplingIntegratorConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::Context,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            match self {
                SamplingIntegratorConfig::NormalsIntegrator(config) => {
                    config.configurable_ui(ui, ctx, scene_edits)
                }
                SamplingIntegratorConfig::AoIntegrator(config) => {
                    config.configurable_ui(ui, ctx, scene_edits)
                }
                SamplingIntegratorConfig::PathIntegrator(config) => {
                    config.configurable_ui(ui, ctx, scene_edits)
                }
                SamplingIntegratorConfig::PathGradIntegrator(config) => {
                    config.configurable_ui(ui, ctx, scene_edits)
                }
                SamplingIntegratorConfig::PathBsdfIntegrator(config) => {
                    config.configurable_ui(ui, ctx, scene_edits)
                }
                SamplingIntegratorConfig::PathNeeIntegrator(config) => {
                    config.configurable_ui(ui, ctx, scene_edits)
                }
                SamplingIntegratorConfig::PathVolIntegrator(config) => {
                    config.configurable_ui(ui, ctx, scene_edits)
                }
            }
        }
    }
}
