use log::{info, warn};
use rayon::prelude::*;
use taranaki_core::{
    bbox::{Bbox2i, Bbox2u},
    config::RenderConfiguration,
    film::{Film, FilmBlock},
    filters::RecFilter,
    integrators::{Integrator, SamplingIntegratorPlugin},
    scene::Scene,
    sensors::SensorPlugin,
    utils::Int,
    utils::{bitmap::Bitmap, random::PCG32, vector::*, Float, UInt},
};

const BLOCK_SIZE: Int = 32;

pub struct Renderer {
    pub use_progressive: bool,
    pub config: RenderConfiguration,
    pub scene: Scene,
}

pub fn render(config: RenderConfiguration) {
    let test_scene = Scene::from_config(&config);

    let renderer = Renderer {
        use_progressive: config.progressive,
        config,
        scene: test_scene,
    };

    renderer.render();
}

impl Renderer {
    pub fn render(&self) {
        info!("Rendering... ");

        let film = Film::new(
            Point2u::new(self.config.im_width, self.config.im_height),
            Some(Bbox2u::new(
                Point2u::new(0, 0),
                Point2u::new(self.config.im_width, self.config.im_height),
            )),
            RecFilter { radius: 0.5 },
            self.config.output_filename.clone(),
        );

        // Compute number of tiles to use for parallel rendering
        let sampling_bounds = film.sampling_bounds();
        let sampling_extent = sampling_bounds.extent();

        println!("sampling_bounds: {}", sampling_bounds);
        println!("sampling_extent: {:?}", sampling_extent);

        let num_blocks = Point2i::new(
            (sampling_extent.x + BLOCK_SIZE - 1) / BLOCK_SIZE,
            (sampling_extent.y + BLOCK_SIZE - 1) / BLOCK_SIZE,
        );

        // Convenience pixel debuging mode
        // TODO
        // if let Some(debug_pixel) = self.config.debug_pixel {
        //     let debug_pixel = (debug_pixel.0 as Float, debug_pixel.1 as Float);
        //     if debug_pixel.0 >= self.config.im_width as Float
        //         || debug_pixel.0 < 0.0
        //         || debug_pixel.1 >= self.config.im_height as Float
        //         || debug_pixel.1 < 0.0
        //     {
        //         panic!(
        //             "debug pixel is out of range for debugging, must be in [0 {}) x [0 {})",
        //             self.config.im_width, self.config.im_height
        //         );
        //     }

        //     warn!("Running in pixel debug mode! (batch rendering and singlethreaded was set automatically)");
        // }
        // We still add all the pixels even for debugging but will just output black pixels if not rendering the debug pixel

        println!("n_tiles : {:?}", num_blocks);

        let mut film_blocks_pos = Vec::with_capacity((num_blocks.x * num_blocks.y) as usize);
        for y in 0..num_blocks.y {
            for x in 0..num_blocks.x {
                film_blocks_pos.push(Point2i::new(x, y));
            }
        }

        // Could later do other things using an enum
        match self.use_progressive {
            false => {
                let bitmap = self.batch_render(film, num_blocks, film_blocks_pos);
                info!("Done!");
                info!("Writting {} to disk...", self.config.output_filename);
                bitmap.write(&self.config.output_filename);
                info!("Done!");
            }

            true => todo!(), //self.progressive_render(film_blocks_pos, &self.config.output_filename),
        };
    }

    fn batch_render(
        &self,
        mut film: Film,
        num_blocks: Point2i,
        film_blocks_pos: Vec<Point2i>,
    ) -> Bitmap {
        println!("film.sampling_bounds(): {}", film.sampling_bounds());
        match &self.scene.integrator {
            Integrator::Sampling(sampling_integrator) => {
                let block_len = film_blocks_pos.len();
                for film_block_pos in film_blocks_pos {
                    // Seed per block
                    let seed = film_block_pos.x + (film_block_pos.y * num_blocks.y);
                    // println!("seed : {}", seed);
                    let mut rng = PCG32::from(seed as u64);

                    let x_min = film.sampling_bounds().min.x + film_block_pos.x * BLOCK_SIZE;
                    let x_max = std::cmp::min(x_min + BLOCK_SIZE, film.sampling_bounds().max.x);
                    let y_min = film.sampling_bounds().min.y + film_block_pos.y * BLOCK_SIZE;
                    let y_max = std::cmp::min(y_min + BLOCK_SIZE, film.sampling_bounds().max.y);
                    let pixel_area_bounds =
                        Bbox2i::new(Point2i::new(x_min, y_min), Point2i::new(x_max, y_max));

                    println!("film_block_pos: {}", film_block_pos);
                    info!("Rendered {}%", 100.0 * seed as Float / block_len as Float);

                    // The pixel_area_bounds represents the whole region which
                    let mut film_block = film.next_film_block(&pixel_area_bounds);

                    println!("desired pixel_area: {}", pixel_area_bounds);
                    println!("film_block_bounds: {}", film_block.bounds);

                    for y in film_block.bounds.min.y..film_block.bounds.max.y {
                        for x in film_block.bounds.min.x..film_block.bounds.max.x {
                            for _ in 0..self.config.spp {
                                // let seed = x as Float
                                //     + im_res.x * (y as Float + im_res.y * sample as Float);
                                // let mut rng = PCG32::from(seed as UInt);
                                let pixel_pos = Point2f::new(
                                    x as Float + rng.next::<Float>(),
                                    y as Float + rng.next::<Float>(),
                                );

                                let (s, t) = (
                                    pixel_pos.x * film.inv_resolution.x,
                                    pixel_pos.y * film.inv_resolution.y,
                                );
                                let ray = self.scene.sensor.get_ray(s, t, &mut rng);

                                let radiance_estimate = sampling_integrator.sample(
                                    ray,
                                    &self.scene,
                                    self.config.max_depth,
                                    &mut rng,
                                );
                                film_block.add_sample(pixel_pos, radiance_estimate, 1.0);
                            }
                        }
                    }

                    let bitmap = Bitmap::new(
                        film_block
                            .data
                            .iter()
                            .map(|pixel_block| {
                                pixel_block.weighted_radiance_estimate / pixel_block.filter_weights
                            })
                            .collect(),
                        Vector2u::new(
                            film_block.bounds.extent().x as UInt,
                            film_block.bounds.extent().y as UInt,
                        ),
                    );
                    bitmap.write(
                        format!(
                            "blocks/block_({}{}).png",
                            film_block_pos.x, film_block_pos.y
                        )
                        .as_ref(),
                    );

                    film.merge_film_block(film_block);

                    // Bitmap::new(
                    //     film.get_current_image(),
                    //     Vector2u::new(
                    //         film.cropped_resolution.x as UInt,
                    //         film.cropped_resolution.y as UInt,
                    //     ),
                    // )
                    // .write(
                    //     format!(
                    //         "merged/mermerged_({}{}).png",
                    //         film_block_pos.x, film_block_pos.y
                    //     )
                    //     .as_ref(),
                    // );
                }

                // } else {
                //     positions.par_iter().map(batch_sample).collect()
                // };

                Bitmap::new(
                    film.get_current_image(),
                    Vector2u::new(
                        film.cropped_resolution.x as UInt,
                        film.cropped_resolution.y as UInt,
                    ),
                )
            }
        }
    }

    fn progressive_render(&self, positions: Vec<(Float, Float)>, filename: &str) {
        let im_res = Vector2f::new(
            self.config.im_width as Float,
            self.config.im_height as Float,
        );

        match &self.scene.integrator {
            Integrator::Sampling(sampling_integrator) => {
                let progression = |(x, y): (Float, Float), sample: UInt| -> Color3f {
                    let seed = x + im_res.x * (y + im_res.y * sample as Float);
                    let mut rng = PCG32::from(seed as UInt);

                    let (s, t) = (
                        (x + rng.next::<Float>()) / (im_res.x - 1.0),
                        (y + rng.next::<Float>()) / (im_res.y - 1.0),
                    );
                    let ray = self.scene.sensor.get_ray(s, t, &mut rng);

                    sampling_integrator.sample(ray, &self.scene, self.config.max_depth, &mut rng)
                };

                let mut final_image = vec![Color3f::new(0.0, 0.0, 0.0); positions.len()];

                (0..self.config.spp).for_each(|sample| {
                    let progression_image: Vec<Color3f> = if self.config.single_threaded {
                        positions
                            .iter()
                            .map(|(x, y)| progression((*x, *y), sample))
                            .collect()
                    } else {
                        positions
                            .par_iter()
                            .map(|(x, y)| progression((*x, *y), sample))
                            .collect()
                    };
                    final_image
                        .iter_mut()
                        .zip(&progression_image)
                        .for_each(|(v1, v2)| *v1 += v2);

                    info!("Rendered progression {} of {}", sample + 1, self.config.spp);
                    let image = Bitmap::new(
                        final_image.clone(),
                        Vector2u::new(im_res.x as UInt, im_res.y as UInt),
                    );
                    image.write(filename);
                });
            }
        }
    }
}
