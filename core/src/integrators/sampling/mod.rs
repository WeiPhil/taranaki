pub mod ao;
pub mod normals;
pub mod path;
pub mod pathbsdf;
pub mod pathnee;
pub mod pathvol;

use crossbeam_channel::Sender;
use rayon::iter::ParallelIterator;

use crate::{
    base::{
        configparsing::{Configurable, TnkiConfigId},
        ray::Ray,
        spectrum::Spectrum,
        vector::Point2f,
        Float, UInt,
    },
    film::{FilmBlock, FilmBlockGenerator, BLOCK_SIZE},
    gen_enum_config,
    integrators::IntegratorInterface,
    renderjob::{ProgressReport, RenderError, RenderJob, RenderSuccess},
    samplers::{Sampler, SamplerInterface},
    scene::Scene,
    sensors::SensorInterface,
};

#[cfg(feature = "spectral")]
use crate::base::spectrum::Zero;

pub use self::ao::*;
pub use self::normals::*;
pub use self::path::*;
pub use self::pathbsdf::*;
pub use self::pathnee::*;
pub use self::pathvol::*;

#[enum_dispatch(SamplingIntegratorInterface)]
#[derive(Debug, Clone)]
pub enum SamplingIntegrator {
    Normals(NormalsIntegrator),
    AmbientOcclusion(AmbientOcclusionIntegrator),
    Path(PathIntegrator),
    PathBsdf(PathBsdfIntegrator),
    PathNee(PathNeeIntegrator),
    PathVol(PathVolIntegrator),
}

gen_enum_config!(SamplingIntegratorConfig for SamplingIntegrator, {
    Normals as "normals" : NormalsIntegratorConfig,
    AmbientOcclusion as "ao" : AmbientOcclusionIntegratorConfig,
    Path as "path" : PathIntegratorConfig,
    PathBsdf as "pathbsdf" : PathBsdfIntegratorConfig,
    PathNee as "pathnee" : PathNeeIntegratorConfig,
    PathVol as "pathvol" : PathVolIntegratorConfig,
});

impl Default for SamplingIntegratorConfig {
    fn default() -> Self {
        SamplingIntegratorConfig::Path(PathIntegratorConfig::default())
    }
}

#[enum_dispatch]
pub trait SamplingIntegratorInterface {
    fn sample(&self, ray: &mut Ray, scene: &Scene, sampler: &mut Sampler) -> Spectrum;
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
                    let pixel_pos = Point2f::new(x as Float, y as Float) + sampler.next_2d();

                    let (mut ray, ray_weight) = scene.sensor.sample_ray(pixel_pos, &mut sampler);

                    #[cfg(feature = "spectral")]
                    if ray.wavelength_pdf[0].is_zero() {
                        continue;
                    }

                    let radiance_estimate = self.sample(&mut ray, scene, &mut sampler);

                    #[cfg(feature = "spectral")]
                    {
                        let weighted_radiance_estimate =
                            (radiance_estimate * ray_weight).to_xyz(&ray.wavelengths);

                        // the ray_weight is simply 1 over the probability of the selected sampled wavelength
                        film_block.add_sample(pixel_pos, weighted_radiance_estimate, 1.0);
                    }
                    #[cfg(feature = "rgb")]
                    {
                        let weighted_radiance_estimate = (radiance_estimate * ray_weight).to_xyz();

                        // ray_weight is just one for rgb
                        film_block.add_sample(pixel_pos, weighted_radiance_estimate, 1.0);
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
fn block_progress_per_spp(total_num_blocks: usize, done_spp: usize, total_spp: usize) -> Float {
    let num_blocks_samples = (total_num_blocks * total_spp) as Float;

    done_spp as Float / num_blocks_samples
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

                scene.sensor.film().merge_film_block(rendered_block);

                // Send progress confirmation
                let block_progress = block_progress_per_spp(total_num_blocks, spp, total_spp);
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
            warn!("Received interrupt signal : render incomplete.");
            Err(RenderError::Interrupted)
        } else {
            Ok(RenderSuccess)
        }
    }
}

impl Configurable for SamplingIntegratorConfig {
    fn id(&self) -> TnkiConfigId {
        match &self {
            SamplingIntegratorConfig::PathVol(config) => config.id(),
            SamplingIntegratorConfig::Path(config) => config.id(),
            SamplingIntegratorConfig::PathBsdf(config) => config.id(),
            SamplingIntegratorConfig::PathNee(config) => config.id(),
            SamplingIntegratorConfig::AmbientOcclusion(config) => config.id(),
            SamplingIntegratorConfig::Normals(config) => config.id(),
        }
    }
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;

    use crate::{base::configparsing::ui::ConfigurableUi, scene::SceneEdit};

    use std::collections::HashMap;

    impl ConfigurableUi for SamplingIntegratorConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            match self {
                SamplingIntegratorConfig::Normals(config) => {
                    config.configurable_ui(ui, ctx, scene_edits)
                }
                SamplingIntegratorConfig::AmbientOcclusion(config) => {
                    config.configurable_ui(ui, ctx, scene_edits)
                }
                SamplingIntegratorConfig::Path(config) => {
                    config.configurable_ui(ui, ctx, scene_edits)
                }
                SamplingIntegratorConfig::PathBsdf(config) => {
                    config.configurable_ui(ui, ctx, scene_edits)
                }
                SamplingIntegratorConfig::PathNee(config) => {
                    config.configurable_ui(ui, ctx, scene_edits)
                }
                SamplingIntegratorConfig::PathVol(config) => {
                    config.configurable_ui(ui, ctx, scene_edits)
                }
            }
        }
    }
}
