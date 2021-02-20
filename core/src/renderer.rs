use std::{path::PathBuf, sync::Arc, time::Instant};

use crate::{
    base::spectrum::ToRGB,
    base::{bitmap::Bitmap, vector::*, Float, UInt},
    film::{Film, FilmBlock, FilmBlockGenerator},
    integrators::{Integrator, SamplingIntegrator, SamplingIntegratorPlugin},
    samplers::{Sampler, SamplerPlugin},
    scene::Scene,
    sensors::SensorPlugin,
};

use log::info;
use rayon::prelude::*;

use std::sync::atomic::{AtomicBool, Ordering as AtomicOrdering};

pub struct Renderer {
    pub use_progressive: bool,
    pub config: RenderConfiguration,
    pub scene: Scene,
    pub film: Arc<Film>,
    /// Indicates if the main thread requested the render to stop
    pub should_stop: Arc<AtomicBool>,
}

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
    /// Output only the specified pixel if not None (debug)
    pub debug_pixel: Option<(UInt, UInt)>,
}

impl RenderConfiguration {
    pub fn new(
        scene_filename: PathBuf,
        output_filename: PathBuf,
        single_threaded: bool,
        progressive: bool,
        debug_pixel: Option<(UInt, UInt)>,
    ) -> RenderConfiguration {
        RenderConfiguration {
            scene_filename,
            output_filename,
            single_threaded,
            progressive,
            debug_pixel,
        }
    }
}

/// Entry point for any render with an optional argument in case the render is always diplayed in the gui
pub fn render(
    scene: Scene,
    film: Arc<Film>,
    config: RenderConfiguration,
    should_stop: Arc<AtomicBool>,
) {
    let renderer = Renderer {
        use_progressive: config.progressive,
        config,
        scene,
        film,
        should_stop,
    };

    renderer.render();
}

impl Renderer {
    pub fn render(&self) {
        info!("Rendering... ");

        let render_time = Instant::now();

        // Render using either progressive or batch rendering
        let bitmap = if self.use_progressive {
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
        bitmap.write(&self.config.output_filename);
        info!("Done!");
    }

    fn render_block<'film>(
        &self,
        mut film_block: FilmBlock<'film>,
        mut sampler: Sampler,
        integrator: &SamplingIntegrator,
        inv_res: Vector2f, // TODO:remove
        sample_count: UInt,
    ) -> FilmBlock<'film> {
        for y in film_block.pixel_area.min.y..film_block.pixel_area.max.y {
            for x in film_block.pixel_area.min.x..film_block.pixel_area.max.x {
                for _ in 0..sample_count {
                    let pixel_pos = Point2f::new(x as Float, y as Float) + sampler.next_2d();

                    let ray = self.scene.sensor.sample_ray(
                        Point2f::from(pixel_pos.coords.component_mul(&inv_res)),
                        &mut sampler,
                    );

                    let radiance_estimate = integrator.sample(ray, &self.scene, &mut sampler);

                    let radiance_estimate = if cfg!(feature = "rgb") {
                        radiance_estimate.to_rgb()
                    } else if cfg!(feature = "spectral") {
                        radiance_estimate.to_rgb()
                    } else {
                        panic!("At least one of spectral or rgb needs to be specified")
                    };

                    film_block.add_sample(pixel_pos, radiance_estimate, 1.0);
                }
            }
        }
        film_block
    }

    fn batch_render(&self) -> Bitmap {
        let film_res = self.film.resolution;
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
                let render_block = |(film_block, sampler): (FilmBlock, Sampler)| {
                    if self.should_stop.load(AtomicOrdering::Relaxed) {
                        return Err("Received interrupt signal : writing partial result to disk.");
                    }

                    // Render a block with the indicated ammount of samples per pixel
                    let sample_count = sampler.sample_count();
                    let rendered_block =
                        self.render_block(film_block, sampler, integrator, inv_res, sample_count);

                    // Acquires the film and add the block's contributions to the final image
                    self.film.merge_film_block(rendered_block);

                    Ok(())
                };

                if self.config.single_threaded {
                    if let Err(message) =
                        Iterator::try_for_each(&mut film_block_generator, render_block)
                    {
                        warn!("{}", message)
                    }
                } else if let Err(message) =
                    ParallelIterator::try_for_each(film_block_generator, render_block)
                {
                    warn!("{}", message)
                };

                Bitmap::new(
                    self.film.get_current_image(),
                    Vector2s::new(film_res.x as usize, film_res.y as usize),
                )
            }
        }
    }

    fn progressive_render(&self) -> Bitmap {
        let film_res = self.film.resolution;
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
                let render_block = |(film_block, sampler): (FilmBlock, Sampler)| {
                    if self.should_stop.load(AtomicOrdering::Relaxed) {
                        return Err("Received interrupt signal : writing partial result to disk.");
                    }
                    // Render a single progression for a block
                    let rendered_block =
                        self.render_block(film_block, sampler, integrator, inv_res, 1);

                    self.film.merge_film_block(rendered_block);

                    Ok(())
                };

                if self.config.single_threaded {
                    if let Err(message) =
                        Iterator::try_for_each(&mut film_block_generator, render_block)
                    {
                        warn!("{}", message)
                    }
                } else if let Err(message) =
                    ParallelIterator::try_for_each(film_block_generator, render_block)
                {
                    warn!("{}", message)
                };

                Bitmap::new(
                    self.film.get_current_image(),
                    Vector2s::new(film_res.x as usize, film_res.y as usize),
                )
            }
        }
    }
}
