use std::{sync::Arc, time::Instant};

use crate::{
    config::RenderConfiguration,
    film::{Film, FilmBlock, FilmBlockGenerator},
    integrators::{Integrator, SamplingIntegrator, SamplingIntegratorPlugin},
    samplers::{Sampler, SamplerPlugin},
    scene::Scene,
    sensors::SensorPlugin,
    utils::{bitmap::Bitmap, vector::*, Float, UInt},
};
use log::info;
use rayon::prelude::*;

pub struct Renderer {
    pub use_progressive: bool,
    pub config: RenderConfiguration,
    pub scene: Scene,
    pub film: Arc<Film>,
}

/// Entry point for any render with an optional argument in case the render is always diplayed in the gui
pub fn render(scene: Scene, film: Arc<Film>, config: RenderConfiguration) {
    // let test_scene = Scene::from_config(&config, &film);

    let renderer = Renderer {
        use_progressive: config.progressive,
        config,
        scene,
        film,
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
                    film_block.add_sample(pixel_pos, radiance_estimate, 1.0);
                }
            }
        }
        film_block
    }

    fn batch_render(&self) -> Bitmap {
        let crop_res = self.film.cropped_res;
        let inv_res = self.film.inv_resolution;

        let film_block_generator = FilmBlockGenerator::new_batch(
            &self.film,
            &self.scene.sampler,
            self.film.filter.clone(),
            self.film.sampling_bounds.clone(),
            self.film.bounds.clone(),
        );

        match &self.scene.integrator {
            Integrator::Sampling(integrator) => {
                let render_block = |(film_block, sampler): (FilmBlock, Sampler)| {
                    // Render a block with the indicated ammount of samples per pixel
                    let sample_count = sampler.sample_count();
                    let rendered_block =
                        self.render_block(film_block, sampler, integrator, inv_res, sample_count);

                    // Acquires the film and add the block's contributions to the final image
                    self.film.merge_film_block(rendered_block);
                };

                if self.config.single_threaded {
                    Iterator::for_each(film_block_generator, render_block);
                } else {
                    ParallelIterator::for_each(film_block_generator, render_block);
                };

                Bitmap::new(
                    self.film.get_current_image(),
                    Vector2u::new(crop_res.x as UInt, crop_res.y as UInt),
                )
            }
        }
    }

    fn progressive_render(&self) -> Bitmap {
        let crop_res = self.film.cropped_res;
        let inv_res = self.film.inv_resolution;

        let film_block_generator = FilmBlockGenerator::new_progressive(
            &self.film,
            &self.scene.sampler,
            self.film.filter.clone(),
            self.film.sampling_bounds.clone(),
            self.film.bounds.clone(),
        );

        match &self.scene.integrator {
            Integrator::Sampling(integrator) => {
                let render_block = |(film_block, sampler): (FilmBlock, Sampler)| {
                    // Render a single progression for a block
                    let rendered_block =
                        self.render_block(film_block, sampler, integrator, inv_res, 1);

                    self.film.merge_film_block(rendered_block);
                };

                if self.config.single_threaded {
                    Iterator::for_each(film_block_generator, render_block);
                } else {
                    ParallelIterator::for_each(film_block_generator, render_block);
                };

                Bitmap::new(
                    self.film.get_current_image(),
                    Vector2u::new(crop_res.x as UInt, crop_res.y as UInt),
                )
            }
        }
    }
}
