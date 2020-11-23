use glium::{implement_vertex, texture, uniform, Surface};
use log::{info, warn};
use rayon::prelude::*;
use taranaki_core::{
    config::RenderConfiguration,
    integrators::{Integrator, SamplingIntegratorPlugin},
    scene::Scene,
    sensors::SensorPlugin,
    utils::{bitmap::Bitmap, random::PCG32, vector::*, Float, UInt},
};

pub struct GuiRenderer {
    pub use_progressive: bool,
    pub config: RenderConfiguration,
    pub scene: Scene,
}

#[derive(Copy, Clone)]
struct VertexGl {
    position: [f32; 2],
    tex_coords: [f32; 2],
}

implement_vertex!(VertexGl, position, tex_coords);

pub fn render(config: RenderConfiguration, display: &glium::Display) {
    let test_scene = Scene::from_config(&config);

    let guirenderer = GuiRenderer {
        use_progressive: config.progressive,
        config,
        scene: test_scene,
    };

    guirenderer.render(display);
}

impl GuiRenderer {
    pub fn render(&self, display: &glium::Display) {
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
        for y in (0..self.config.im_height).rev() {
            for x in 0..self.config.im_width {
                positions.push((x as Float, y as Float));
            }
        }

        // Could later do other things using an enum
        match self.use_progressive {
            false => {
                todo!();
            }

            true => self.progressive_render(display, positions, &self.config.output_filename),
        };
    }

    fn _batch_render(&self, positions: Vec<(Float, Float)>) -> Bitmap {
        let im_res = Vector2f::new(
            self.config.im_width as Float,
            self.config.im_height as Float,
        );

        match &self.scene.integrator {
            Integrator::Sampling(sampling_integrator) => {
                let batch_sample = |(x, y): &(Float, Float)| -> Color3f {
                    // If debugging only output non zero contributions for the pixel beeing debugged
                    if let Some(debug_pixel) = self.config.debug_pixel {
                        if *x as UInt != debug_pixel.0 || *y as UInt != debug_pixel.1 {
                            return Color3f::zeros();
                        }
                    }

                    (0..self.config.spp)
                        .map(|sample| {
                            let seed = x + im_res.x * (y + im_res.y * sample as Float);
                            let mut rng = PCG32::from(seed as UInt);

                            let (s, t) = (
                                (x + rng.next::<Float>()) / (im_res.x - 1.0),
                                (y + rng.next::<Float>()) / (im_res.y - 1.0),
                            );
                            let ray = self.scene.sensor.get_ray(s, t, &mut rng);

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

    fn progressive_render(
        &self,
        display: &glium::Display,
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

                    let inv_samples = 1.0 / (sample as Float + 1.0);
                    let image_data: Vec<f32> = final_image
                        .clone()
                        .iter()
                        .flat_map(|c| c.iter())
                        .map(|e| (*e * inv_samples) as f32)
                        .collect();

                    let image_dimensions = (im_res.x as u32, im_res.y as u32);
                    let image = texture::RawImage2d::from_raw_rgb_reversed(
                        image_data.as_slice(),
                        image_dimensions,
                    );
                    let render_texture = glium::texture::Texture2d::new(display, image).unwrap();

                    // Drawing
                    let mut frame = display.draw();
                    frame.clear_color(0.0, 0.0, 1.0, 1.0);

                    // Vertex shader used by the program (input are vertex positions which are then transformed and processed by the pipeline)
                    let vertex_shader_src = std::fs::read_to_string("data/shader.vert").unwrap();

                    // For every position and the interpolated pixels inbetween this outputs a color after some computations
                    let fragment_shader_src = std::fs::read_to_string("data/shader.frag").unwrap();

                    // The program that creates
                    let program = glium::Program::from_source(
                        display,
                        vertex_shader_src.as_ref(),
                        fragment_shader_src.as_ref(),
                        None,
                    )
                    .unwrap();

                    let plane = glium::vertex::VertexBuffer::new(
                        display,
                        &[
                            VertexGl {
                                position: [-1.0, 1.0],
                                tex_coords: [0.0, 1.0],
                            },
                            VertexGl {
                                position: [-1.0, -1.0],
                                tex_coords: [0.0, 0.0],
                            },
                            VertexGl {
                                position: [1.0, -1.0],
                                tex_coords: [1.0, 0.0],
                            },
                            VertexGl {
                                position: [1.0, 1.0],
                                tex_coords: [1.0, 1.0],
                            },
                        ],
                    )
                    .unwrap();

                    let plane_indices = glium::IndexBuffer::new(
                        display,
                        glium::index::PrimitiveType::TrianglesList,
                        &[0, 1, 2, 0, 2, 3u16],
                    )
                    .unwrap();

                    frame
                        .draw(
                            &plane,
                            &plane_indices,
                            &program,
                            &uniform! {
                                samples: sample as f32 + 1.0,
                                aspect_ratio: self.config.aspect_ratio,
                                tex: &render_texture,
                            }, //&glium::uniforms::EmptyUniforms,
                            &Default::default(),
                        )
                        .unwrap();

                    frame.finish().unwrap();

                    // let image = Bitmap::new(
                    //     final_image.clone(),
                    //     Vector2u::new(im_res.x as UInt, im_res.y as UInt),
                    // );
                    // image.write(filename, sample + 1);
                });
            }
        }
    }
}
