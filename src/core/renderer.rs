use super::{integrators::Integrator, sensors::Sensor};
use crate::core::hittable::*;
use crate::{
    utils::{image::Image, random::PCG32, vector::*, Float, UInt},
    RenderConfiguration,
};
use rayon::prelude::*;
use std::{
    io::Error,
    marker::{Send, Sync},
    sync::Arc,
};

pub struct Renderer {
    pub sensor: Arc<dyn Sensor + Sync + Send>,
    pub use_progressive: bool,
    pub integrator: Integrator,
    pub config: RenderConfiguration,
    pub scene: HittableList,
}

impl Renderer {
    pub fn render(&self) -> Result<(), Error> {
        println!("Rendering... ");

        let mut positions: Vec<(Float, Float)> =
            Vec::with_capacity(self.config.im_height as usize * self.config.im_width as usize);

        // Creating position vector of the pixels
        for y in (0..self.config.im_height).rev() {
            for x in 0..self.config.im_width {
                positions.push((x as Float, y as Float));
            }
        }

        // Could later do other things using an enum
        let image = match self.use_progressive {
            false => self.batch_render(positions),
            true => self.progressive_render(positions),
        };
        println!("Done!");

        image.write_image(&self.config.output_filename, self.config.spp)
    }

    fn batch_render(&self, positions: Vec<(Float, Float)>) -> Image {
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
                            let ray = self.sensor.get_ray(s, t, rng.next());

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

                Image::new(data, Vector2u::new(im_res.x as UInt, im_res.y as UInt))
            }
        }
    }

    fn progressive_render(&self, _positions: Vec<(Float, Float)>) -> Image {
        unimplemented!()
    }
}

// pub fn trace_ray(mut ray: Ray, world: &HittableList, max_depth: UInt, rng: &mut PCG32) -> Color3f {
//     let mut throughput = Vector3f::new(1.0, 1.0, 1.0);
//     let mut bounces = 0;

//     while let Some(rec) = world.ray_intersect(&ray, 0.001, Float::MAX) {
//         if bounces < max_depth {
//             let (intersection, attenuation) = rec.bsdf().scatter(&ray, &rec, rng.next());
//             if let Some(new_ray) = intersection {
//                 ray = new_ray;
//                 throughput.component_mul_assign(&attenuation);
//                 bounces += 1;
//                 continue;
//             }
//         }
//         return Vector3f::zeros();
//     }

//     let unit_direction = ray.dir().normalize();
//     let t = 0.5 * (unit_direction[1] + 1.0);
//     let envmap_color = (1. - t) * Vector3f::new(1.0, 1.0, 1.0) + t * Vector3f::new(0.5, 0.7, 1.0);
//     throughput.component_mul(&envmap_color)
// }
