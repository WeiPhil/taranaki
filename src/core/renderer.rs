use super::{integrators::Integrator, sensors::Sensor};
use crate::core::scene::Scene;
use crate::{
    utils::{bitmap::Bitmap, random::PCG32, vector::*, Float, UInt},
    RenderConfiguration,
};
use rayon::prelude::*;
use std::{
    marker::{Send, Sync},
    sync::Arc,
};

pub struct Renderer {
    pub sensor: Arc<dyn Sensor + Sync + Send>,
    pub use_progressive: bool,
    pub integrator: Integrator,
    pub config: RenderConfiguration,
    pub scene: Scene,
}

impl Renderer {
    pub fn render(&self) {
        info!("Rendering... ");

        let mut positions;

        // Nice for debuging pixel just add the pixels here
        if !cfg!(feature = "pixel_debug") {
            positions =
                Vec::with_capacity(self.config.im_height as usize * self.config.im_width as usize);

            // Creating position vector of the pixels
            for y in (0..self.config.im_height).rev() {
                for x in 0..self.config.im_width {
                    positions.push((x as Float, y as Float));
                }
            }
        } else {
            let debug_pixel = (250 as Float, 111 as Float);
            if debug_pixel.0 >= self.config.im_width as Float
                || debug_pixel.0 < 0.0
                || debug_pixel.1 >= self.config.im_height as Float
                || debug_pixel.1 < 0.0
            {
                panic!(
                    "debug pixel is out of range for debugging, must be in [0 {}) x [0 {})",
                    self.config.im_width, self.config.im_height
                );
            }

            warn!("Running in pixel debug mode!");
            positions = vec![debug_pixel];
        }

        // Could later do other things using an enum
        match self.use_progressive {
            false => {
                let bitmap = self.batch_render(positions);
                info!("Done!");
                info!("Writting {} to disk...", self.config.output_filename);
                bitmap.write(&self.config.output_filename, self.config.spp);
                info!("Done!");
            }

            true => self.progressive_render(positions, &self.config.output_filename),
        };
    }

    fn batch_render(&self, positions: Vec<(Float, Float)>) -> Bitmap {
        let im_res = Vector2f::new(
            self.config.im_width as Float,
            self.config.im_height as Float,
        );

        match &self.integrator {
            Integrator::SamplingIntegrator(sampling_integrator) => {
                let batch_sample = |(x, y): &(Float, Float)| -> Color3f {
                    (0..self.config.spp)
                        .map(|sample| {
                            let seed = x + im_res.x * (y + im_res.y * sample as Float);
                            let mut rng = PCG32::from(seed as UInt);

                            let (s, t) = (
                                (x + rng.next::<Float>()) / (im_res.x - 1.0),
                                (y + rng.next::<Float>()) / (im_res.y - 1.0),
                            );
                            let ray = self.sensor.get_ray(s, t, &mut rng);

                            sampling_integrator.sample(
                                ray,
                                &self.scene,
                                self.config.max_depth,
                                &mut rng,
                            )
                        })
                        .sum()
                };

                let data = if self.config.single_threaded {
                    positions.iter().map(batch_sample).collect()
                } else {
                    positions.par_iter().map(batch_sample).collect()
                };

                Bitmap::new(data, Vector2u::new(im_res.x as UInt, im_res.y as UInt))
            }
        }
    }

    fn progressive_render(&self, positions: Vec<(Float, Float)>, filename: &str) {
        let im_res = Vector2f::new(
            self.config.im_width as Float,
            self.config.im_height as Float,
        );

        match &self.integrator {
            Integrator::SamplingIntegrator(sampling_integrator) => {
                let progression = |(x, y): (Float, Float), sample: UInt| -> Color3f {
                    let seed = x + im_res.x * (y + im_res.y * sample as Float);
                    let mut rng = PCG32::from(seed as UInt);

                    let (s, t) = (
                        (x + rng.next::<Float>()) / (im_res.x - 1.0),
                        (y + rng.next::<Float>()) / (im_res.y - 1.0),
                    );
                    let ray = self.sensor.get_ray(s, t, &mut rng);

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
                    image.write(filename, sample + 1);
                });
            }
        }
    }
}
