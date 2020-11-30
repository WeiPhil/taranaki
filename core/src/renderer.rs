use std::{
    sync::{Arc, Mutex},
    time::Instant,
};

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
}

/// Entry point for any render with an optional argument in case the render is always diplayed in the gui
pub fn render(film: Arc<Mutex<Film>>, config: RenderConfiguration) {
    let test_scene = Scene::from_config(&config);

    let renderer = Renderer {
        use_progressive: config.progressive,
        config,
        scene: test_scene,
    };

    renderer.render(film);
}

impl Renderer {
    pub fn render(&self, film: Arc<Mutex<Film>>) {
        info!("Rendering... ");

        let render_time = Instant::now();

        // Render using either progressive or batch rendering
        let bitmap = if self.use_progressive {
            self.progressive_render(film)
        } else {
            self.batch_render(film)
        };

        let elapsed_time = render_time.elapsed().as_secs();
        if elapsed_time > 60 {
            info!("Done in {}m{}", elapsed_time / 60, elapsed_time % 60);
        } else {
            info!("Done in {}s", elapsed_time);
        }

        info!("Writting {} to disk...", self.config.output_filename);
        bitmap.write(&self.config.output_filename);
        info!("Done!");
    }

    fn render_block(
        &self,
        mut film_block: FilmBlock,
        mut sampler: Sampler,
        integrator: &SamplingIntegrator,
        inv_res: Vector2f, // TODO:remove
        spp: UInt,
    ) -> FilmBlock {
        for y in film_block.pixel_area.min.y..film_block.pixel_area.max.y {
            for x in film_block.pixel_area.min.x..film_block.pixel_area.max.x {
                for _ in 0..spp {
                    let pixel_pos = Point2f::new(x as Float, y as Float) + sampler.next_2d();

                    let (s, t) = (pixel_pos.x * inv_res.x, pixel_pos.y * inv_res.y);
                    let ray = self.scene.sensor.sample_ray(s, t, &mut sampler);

                    let radiance_estimate =
                        integrator.sample(ray, &self.scene, self.config.max_depth, &mut sampler);
                    film_block.add_sample(pixel_pos, radiance_estimate, 1.0);
                }
            }
        }
        film_block
    }

    fn batch_render(&self, film: Arc<Mutex<Film>>) -> Bitmap {
        let mutex_film = film.lock().unwrap();
        let crop_res = mutex_film.cropped_res;
        let inv_res = mutex_film.inv_resolution;

        let film_block_generator = FilmBlockGenerator::new_batch(
            mutex_film.filter.clone(),
            mutex_film.sampling_bounds.clone(),
            mutex_film.bounds.clone(),
        );

        drop(mutex_film);

        match &self.scene.integrator {
            Integrator::Sampling(integrator) => {
                let render_block = |(film_block, sampler): (FilmBlock, Sampler)| {
                    // Render a block with the indicated ammount of samples per pixel
                    let rendered_block = self.render_block(
                        film_block,
                        sampler,
                        integrator,
                        inv_res,
                        self.config.spp,
                    );

                    // Acquires the film and add the block's contributions to the final image
                    let mut acquired_film = film.lock().unwrap();
                    acquired_film.merge_film_block(rendered_block);
                };

                if self.config.single_threaded {
                    Iterator::for_each(film_block_generator, render_block);
                } else {
                    ParallelIterator::for_each(film_block_generator, render_block);
                };

                Bitmap::new(
                    film.lock().unwrap().get_current_image(),
                    Vector2u::new(crop_res.x as UInt, crop_res.y as UInt),
                )
            }
        }
    }

    fn progressive_render(&self, film: Arc<Mutex<Film>>) -> Bitmap {
        let factor = 1;
        let mutex_film = film.lock().unwrap();
        let crop_res = mutex_film.cropped_res;
        let inv_res = mutex_film.inv_resolution;

        let film_block_generator = FilmBlockGenerator::new_progressive(
            mutex_film.filter.clone(),
            mutex_film.sampling_bounds.clone(),
            mutex_film.bounds.clone(),
            self.config.spp / factor,
        );

        drop(mutex_film);

        match &self.scene.integrator {
            Integrator::Sampling(integrator) => {
                let render_block = |(film_block, sampler): (FilmBlock, Sampler)| {
                    // Render a single progression for a block
                    let rendered_block =
                        self.render_block(film_block, sampler, integrator, inv_res, factor);

                    // Acquires the film and add the block's contributions to the final image
                    let mut acquired_film = film.lock().unwrap();
                    acquired_film.merge_film_block(rendered_block);
                };

                if self.config.single_threaded {
                    Iterator::for_each(film_block_generator, render_block);
                } else {
                    ParallelIterator::for_each(film_block_generator, render_block);
                };

                Bitmap::new(
                    film.lock().unwrap().get_current_image(),
                    Vector2u::new(crop_res.x as UInt, crop_res.y as UInt),
                )
            }
        }
    }
}
