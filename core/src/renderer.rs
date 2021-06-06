use std::{path::PathBuf, sync::Arc, thread::ThreadId, time::Instant};

use crate::{
    base::{
        bbox::Bbox2i,
        bitmap::{BitmapStorage, DataFormat},
        spectrum::Spectrum,
        vector::*,
        Float, UInt,
    },
    film::{Film, FilmBlock, FilmBlockGenerator, BLOCK_SIZE},
    integrators::{Integrator, SamplingIntegrator, SamplingIntegratorPlugin},
    parser::TnkiParser,
    samplers::{Sampler, SamplerPlugin},
    scene::Scene,
    sensors::SensorPlugin,
};

use log::info;
use rayon::prelude::*;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering as AtomicOrdering};

use crossbeam_channel::Sender;

pub struct Renderer {
    pub render_job: RenderJob,
    /// Indicates if the main thread requested the render to stop
    pub should_stop: Arc<AtomicBool>,
    /// A simple progress sender (number of blocks completeded * samples count per block)
    progress: Arc<AtomicUsize>,
    block_progress_sender: Option<Sender<(Bbox2i, ThreadId)>>,
}

/// A struct representing a render interrupt that can be catched
/// and handled appropriately
#[derive(Debug, Clone)]
pub struct RenderInterrupt;

#[derive(Debug, Clone)]
pub struct RenderJob {
    /// Scene filename
    pub scene_filename: PathBuf,
    /// Ouput path of the render
    pub output_filename: PathBuf,
    /// Use single threaded? (debug)
    pub scene: Arc<Scene>,
    /// Film
    pub film: Arc<Film>,
    /// Use single threaded? (debug)
    pub single_threaded: bool,
    /// Use progressive rendering
    pub progressive: bool,
    /// Number of blocks * spp to process in total
    num_blocks_samples: usize,
}

impl RenderJob {
    pub fn new(
        scene_filename: PathBuf,
        output_filename: PathBuf,
        single_threaded: bool,
        progressive: bool,
    ) -> RenderJob {
        let (scene, film) = TnkiParser::load_scene(&scene_filename);

        let num_blocks_samples = (film.sampling_bounds.extent().fold(1, |acc, val| {
            acc * ((val as UInt + BLOCK_SIZE - 1) / BLOCK_SIZE)
        }) * scene.sampler.sample_count()) as usize;

        RenderJob {
            scene_filename,
            output_filename,
            scene,
            film,
            single_threaded,
            progressive,
            num_blocks_samples,
        }
    }

    pub fn clone_and_clear_film(&self) -> RenderJob {
        let cleared_film = self.film.clone_and_clear_buffer();

        RenderJob {
            scene_filename: self.scene_filename.clone(),
            output_filename: self.output_filename.clone(),
            scene: self.scene.clone(),
            film: Arc::new(cleared_film),
            single_threaded: self.single_threaded,
            progressive: self.progressive,
            num_blocks_samples: self.num_blocks_samples,
        }
    }

    pub fn num_blocks_samples(&self) -> usize {
        self.num_blocks_samples
    }

    pub fn set_progressive(&mut self, progressive: bool) {
        self.progressive = progressive;
    }

    pub fn set_single_threaded(&mut self, single_threaded: bool) {
        self.single_threaded = single_threaded;
    }

    pub fn set_output_filename(&mut self, output_filename: PathBuf) {
        self.output_filename = output_filename;
    }
}

/// Entry point for any render with an optional argument in case the render is always diplayed in the gui
pub fn render(
    render_job: RenderJob,
    should_stop: Arc<AtomicBool>,
    progress: Arc<AtomicUsize>,
    block_progress_sender: Option<Sender<(Bbox2i, ThreadId)>>,
) {
    let renderer = Renderer {
        render_job,
        should_stop,
        progress,
        block_progress_sender,
    };

    renderer.render();
}

impl Renderer {
    pub fn render(&self) {
        info!("Rendering... ");

        let render_time = Instant::now();

        // Render using either progressive or batch rendering
        let mut bitmap = if self.render_job.progressive {
            self.progressive_render()
        } else {
            self.batch_render()
        };

        let elapsed_time = render_time.elapsed().as_secs();
        if elapsed_time > 60 {
            info!("Done in {}m{}", elapsed_time / 60, elapsed_time % 60);
        } else {
            info!("Done in {}s", elapsed_time);
        }

        info!("Writting {:?} to disk...", self.render_job.output_filename);

        bitmap.write(
            &self.render_job.output_filename,
            DataFormat::Auto == self.film().output_format,
        );

        info!("Done!");
    }

    fn render_block<'film>(
        &self,
        mut film_block: FilmBlock<'film>,
        mut sampler: Sampler,
        integrator: &SamplingIntegrator,
        inv_res: Vector2f, // TODO:remove
        sample_count: UInt,
    ) -> Result<FilmBlock<'film>, RenderInterrupt> {
        // Send info on block processed
        if let Some(sender) = &self.block_progress_sender {
            sender
                .send((film_block.bounds.clone(), std::thread::current().id()))
                .unwrap();
        }
        for y in film_block.pixel_area.min.y..film_block.pixel_area.max.y {
            for x in film_block.pixel_area.min.x..film_block.pixel_area.max.x {
                for _ in 0..sample_count {
                    let pixel_pos = Point2f::new(x as Float, y as Float) + sampler.next_2d();

                    let mut ray = self.scene().sensor.sample_ray(
                        Point2f::from(pixel_pos.coords.component_mul(&inv_res)),
                        &mut sampler,
                    );

                    let radiance_estimate: Spectrum =
                        integrator.sample(&mut ray, &self.scene(), &mut sampler);

                    #[cfg(feature = "spectral")]
                    let radiance_estimate = radiance_estimate.to_xyz(&ray.wavelengths);
                    #[cfg(feature = "rgb")]
                    let radiance_estimate = radiance_estimate.to_xyz();

                    film_block.add_sample(pixel_pos, radiance_estimate, 1.0);
                }
                if self.should_stop.load(AtomicOrdering::Relaxed) {
                    return Err(RenderInterrupt);
                }
            }
        }

        Ok(film_block)
    }

    fn batch_render(&self) -> BitmapStorage {
        let inv_res = self.film().inv_resolution;

        let mut film_block_generator = FilmBlockGenerator::new_batch(
            &self.film(),
            &self.scene().sampler,
            self.film().filter.clone(),
            self.film().sampling_bounds.clone(),
            self.film().bounds.clone(),
        );

        match &self.scene().integrator {
            Integrator::Sampling(integrator) => {
                let render_block =
                    |(film_block, sampler): (FilmBlock, Sampler)| -> Result<(), RenderInterrupt> {
                        // Render a block with the indicated ammount of samples per pixel
                        let sample_count = sampler.sample_count();
                        let rendered_block = self.render_block(
                            film_block,
                            sampler,
                            integrator,
                            inv_res,
                            sample_count,
                        )?;

                        // Acquires the film and add the block's contributions to the final image
                        self.film().merge_film_block(rendered_block);
                        self.progress
                            .fetch_add(sample_count as usize, AtomicOrdering::Relaxed);

                        Ok(())
                    };

                if self.render_job.single_threaded {
                    if let Err(RenderInterrupt) =
                        Iterator::try_for_each(&mut film_block_generator, render_block)
                    {
                        warn!("Received interrupt signal : writing partial result to disk.")
                    } else {
                    }
                } else if let Err(RenderInterrupt) =
                    ParallelIterator::try_for_each(film_block_generator, render_block)
                {
                    warn!("Received interrupt signal : writing partial result to disk.")
                };

                self.film().create_bitmap_from_film()
            }
        }
    }

    fn progressive_render(&self) -> BitmapStorage {
        let inv_res = self.film().inv_resolution;

        let mut film_block_generator = FilmBlockGenerator::new_progressive(
            &self.film(),
            &self.scene().sampler,
            self.film().filter.clone(),
            self.film().sampling_bounds.clone(),
            self.film().bounds.clone(),
        );

        match &self.scene().integrator {
            Integrator::Sampling(integrator) => {
                let render_block =
                    |(film_block, sampler): (FilmBlock, Sampler)| -> Result<(), RenderInterrupt> {
                        // Render a single progression for a block
                        let rendered_block =
                            self.render_block(film_block, sampler, integrator, inv_res, 1)?;

                        self.film().merge_film_block(rendered_block);
                        self.progress.fetch_add(1, AtomicOrdering::Relaxed);

                        Ok(())
                    };

                if self.render_job.single_threaded {
                    if let Err(RenderInterrupt) =
                        Iterator::try_for_each(&mut film_block_generator, render_block)
                    {
                        warn!("Received interrupt signal : writing partial result to disk.")
                    }
                } else if let Err(RenderInterrupt) =
                    ParallelIterator::try_for_each(film_block_generator, render_block)
                {
                    warn!("Received interrupt signal : writing partial result to disk.")
                };

                self.film().create_bitmap_from_film()
            }
        }
    }

    pub fn scene(&self) -> &Arc<Scene> {
        &self.render_job.scene
    }

    pub fn film(&self) -> &Arc<Film> {
        &self.render_job.film
    }
}
