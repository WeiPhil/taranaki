use std::sync::mpsc::Sender;

use log::{debug, error, info, warn};
use rayon::prelude::*;
use taranaki_core::{
    config::RenderConfiguration,
    integrators::{Integrator, SamplingIntegratorPlugin},
    samplers::Independent,
    samplers::{Sampler, SamplerPlugin},
    scene::Scene,
    sensors::SensorPlugin,
    utils::{bitmap::Bitmap, vector::*, Float, UInt},
};

pub struct GuiRenderer {
    pub use_progressive: bool,
    pub config: RenderConfiguration,
    pub scene: Scene,
}

pub fn render(config: RenderConfiguration, render_tx: Sender<(u32, Vec<f32>)>) {
    let test_scene = Scene::from_config(&config);

    let guirenderer = GuiRenderer {
        use_progressive: config.progressive,
        config,
        scene: test_scene,
    };

    guirenderer.render(render_tx);
}

impl GuiRenderer {
    pub fn render(&self, render_tx: Sender<(u32, Vec<f32>)>) {
        info!("Rendering to GUI... ");

        let mut positions;

        // Convenience pixel debuging mode
        if let Some(debug_pixel) = self.config.debug_pixel {
            let debug_pixel = (debug_pixel.0 as Float, debug_pixel.1 as Float);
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

            warn!("Running in pixel debug mode! (batch rendering and singlethreaded was set automatically)");
        }
        // We still add all the pixels even for debugging but will just output black pixels if not rendering the debug pixel
        positions =
            Vec::with_capacity(self.config.im_height as usize * self.config.im_width as usize);

        // Creating position vector of the pixels
        for y in 0..self.config.im_height {
            for x in 0..self.config.im_width {
                positions.push((x as Float, y as Float));
            }
        }

        // Could later do other things using an enum
        match self.use_progressive {
            false => {
                todo!();
            }

            true => self.progressive_render(render_tx, positions, &self.config.output_filename),
        };
    }

    fn _batch_render(&self, positions: Vec<(Float, Float)>) -> Bitmap {
        let im_res = Vector2f::new(
            self.config.im_width as Float,
            self.config.im_height as Float,
        );

        match &self.scene.integrator {
            Integrator::Sampling(sampling_integrator) => {
                let batch_sample = |(x, y): (Float, Float)| -> Color3f {
                    // If debugging only output non zero contributions for the pixel beeing debugged
                    if let Some(debug_pixel) = self.config.debug_pixel {
                        if x as UInt != debug_pixel.0 || y as UInt != debug_pixel.1 {
                            return Color3f::zeros();
                        }
                    }

                    (0..self.config.spp)
                        .map(|sample| {
                            let seed = x + im_res.x * (y + im_res.y * sample as Float);
                            let mut sampler = Sampler::Independent(Independent::new(seed as UInt));

                            let pixel_pos = Point2f::new(x, y) + sampler.next_2d();

                            let (s, t) = (
                                pixel_pos.x / (im_res.x - 1.0),
                                pixel_pos.y / (im_res.y - 1.0),
                            );

                            let ray = self.scene.sensor.sample_ray(s, t, &mut sampler);

                            sampling_integrator.sample(
                                ray,
                                &self.scene,
                                self.config.max_depth,
                                &mut sampler,
                            )
                        })
                        .sum()
                };

                let data = if self.config.single_threaded {
                    positions.into_iter().map(batch_sample).collect()
                } else {
                    positions.into_par_iter().map(batch_sample).collect()
                };

                Bitmap::new(data, Vector2u::new(im_res.x as UInt, im_res.y as UInt))
            }
        }
    }

    fn progressive_render(
        &self,
        render_tx: Sender<(u32, Vec<f32>)>,
        positions: Vec<(Float, Float)>,
        _filename: &str,
    ) {
        let im_res = Vector2f::new(
            self.config.im_width as Float,
            self.config.im_height as Float,
        );

        match &self.scene.integrator {
            Integrator::Sampling(sampling_integrator) => {
                let progression = |(x, y): (Float, Float), sample: UInt| -> Color3f {
                    let seed = x + im_res.x * (y + im_res.y * sample as Float);
                    let mut sampler = Sampler::Independent(Independent::new(seed as UInt));

                    let pixel_pos = Point2f::new(x, y) + sampler.next_2d();

                    let (s, t) = (
                        pixel_pos.x / (im_res.x - 1.0),
                        pixel_pos.y / (im_res.y - 1.0),
                    );
                    let ray = self.scene.sensor.sample_ray(s, t, &mut sampler);

                    sampling_integrator.sample(
                        ray,
                        &self.scene,
                        self.config.max_depth,
                        &mut sampler,
                    )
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

                    debug!("Rendered progression {} of {}", sample + 1, self.config.spp);

                    let inv_samples = 1.0 / (sample as Float + 1.0);
                    let image_data: Vec<f32> = final_image
                        .clone()
                        .iter()
                        .flat_map(|c| c.iter())
                        .map(|e| (*e * inv_samples) as f32)
                        .collect();

                    match render_tx.send(((sample + 1) as u32, image_data)) {
                        Ok(()) => debug!("Successfully Sent progression {} !", sample + 1),
                        Err(err) => {
                            error!(
                                "Something went terribly wrong while sending the data : {}",
                                err
                            )
                        }
                    }
                });
            }
        }
    }
}
