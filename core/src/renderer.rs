use std::{path::PathBuf, sync::Arc, time::Instant};

use crate::{
    base::{
        bitmap::{BitmapStorage, DataFormat},
        spectrum::Spectrum,
        vector::*,
        Float, UInt,
    },
    film::{Film, FilmBlock, FilmBlockGenerator},
    integrators::{Integrator, SamplingIntegrator, SamplingIntegratorPlugin},
    samplers::{Sampler, SamplerPlugin},
    scene::Scene,
    sensors::SensorPlugin,
};

use log::info;
use rayon::prelude::*;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering as AtomicOrdering};

pub struct Renderer {
    pub use_progressive: bool,
    pub config: RenderConfiguration,
    pub scene: Scene,
    pub film: Arc<Film>,
    /// Indicates if the main thread requested the render to stop
    pub should_stop: Arc<AtomicBool>,
    /// A simple progress sender (number of blocks completeded * samples count per block)
    progress: Arc<AtomicUsize>,
}

/// A struct representing a render interrupt that can be catched
/// and handled appropriately
#[derive(Debug, Clone)]
pub struct RenderInterrupt;

#[derive(Clone, Debug)]
pub struct RenderConfiguration {
    /// Scene input filename
    pub scene_filename: PathBuf,
    /// Ouput path of the render
    pub output_filename: PathBuf,
    /// Use single threaded? (debug)
    pub single_threaded: bool,
    /// Use progressive rendering
    pub progressive: bool,
}

impl RenderConfiguration {
    pub fn new(
        scene_filename: PathBuf,
        output_filename: PathBuf,
        single_threaded: bool,
        progressive: bool,
    ) -> RenderConfiguration {
        RenderConfiguration {
            scene_filename,
            output_filename,
            single_threaded,
            progressive,
        }
    }
}

/// Entry point for any render with an optional argument in case the render is always diplayed in the gui
pub fn render(
    scene: Scene,
    film: Arc<Film>,
    config: RenderConfiguration,
    should_stop: Arc<AtomicBool>,
    progress: Arc<AtomicUsize>,
) {
    let renderer = Renderer {
        use_progressive: config.progressive,
        config,
        scene,
        film,
        should_stop,
        progress,
    };

    renderer.render();
}

impl Renderer {
    pub fn render(&self) {
        info!("Rendering... ");

        let render_time = Instant::now();

        // Render using either progressive or batch rendering
        let mut bitmap = if self.use_progressive {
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

        info!("Writting {:?} to disk...", self.config.output_filename);

        bitmap.write(
            &self.config.output_filename,
            DataFormat::Auto == self.film.output_format,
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
        for y in film_block.pixel_area.min.y..film_block.pixel_area.max.y {
            for x in film_block.pixel_area.min.x..film_block.pixel_area.max.x {
                for _ in 0..sample_count {
                    let pixel_pos = Point2f::new(x as Float, y as Float) + sampler.next_2d();

                    let mut ray = self.scene.sensor.sample_ray(
                        Point2f::from(pixel_pos.coords.component_mul(&inv_res)),
                        &mut sampler,
                    );

                    let radiance_estimate: Spectrum =
                        integrator.sample(&mut ray, &self.scene, &mut sampler);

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
        let inv_res = self.film.inv_resolution;

        let mut film_block_generator = FilmBlockGenerator::new_batch(
            &self.film,
            &self.scene.sampler,
            self.film.filter.clone(),
            self.film.sampling_bounds.clone(),
            self.film.bounds.clone(),
        );

        match &self.scene.integrator {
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
                        self.film.merge_film_block(rendered_block);
                        self.progress
                            .fetch_add(sample_count as usize, AtomicOrdering::Relaxed);

                        Ok(())
                    };

                if self.config.single_threaded {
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

                self.film.create_bitmap_from_film()
            }
        }
    }

    fn progressive_render(&self) -> BitmapStorage {
        let inv_res = self.film.inv_resolution;

        let mut film_block_generator = FilmBlockGenerator::new_progressive(
            &self.film,
            &self.scene.sampler,
            self.film.filter.clone(),
            self.film.sampling_bounds.clone(),
            self.film.bounds.clone(),
        );

        match &self.scene.integrator {
            Integrator::Sampling(integrator) => {
                let render_block =
                    |(film_block, sampler): (FilmBlock, Sampler)| -> Result<(), RenderInterrupt> {
                        // Render a single progression for a block
                        let rendered_block =
                            self.render_block(film_block, sampler, integrator, inv_res, 1)?;

                        self.film.merge_film_block(rendered_block);
                        self.progress.fetch_add(1, AtomicOrdering::Relaxed);

                        Ok(())
                    };

                if self.config.single_threaded {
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

                self.film.create_bitmap_from_film()
            }
        }
    }
}
