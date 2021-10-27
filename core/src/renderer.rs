use std::sync::Arc;

use crate::{
    base::{spectrum::Spectrum, vector::*, Float},
    film::{Film, FilmBlock, FilmBlockGenerator},
    integrators::{Integrator, SamplingIntegrator, SamplingIntegratorInterface},
    renderjob::RenderJob,
    samplers::{Sampler, SamplerInterface},
    scene::Scene,
    sensors::SensorInterface,
};

use crossbeam_channel::Sender;
use rayon::prelude::*;

use std::thread::ThreadId;

#[cfg(feature = "gui")]
use crate::base::bbox::Bbox2i;

#[cfg(feature = "spectral")]
use crate::base::vector::Zero;

pub struct Renderer {
    /// The render job to execute.
    /// We use an Arc to allow convenient read-only access from other threads
    pub render_job: Arc<RenderJob>,
    /// A simple progress sender (number of blocks completeded * samples count per block)
    // An optional event sender when the gui is used with the renderer
    progress_sender: Option<Sender<ProgressData>>,
}

/// The result of a successfull render
pub struct RenderSuccess;
/// The result of an incomplete render
pub enum RenderError {
    Interrupted,
}

pub enum ProgressData {
    #[cfg(feature = "gui")]
    StartBlock((Bbox2i, ThreadId)),
    EndBlock((usize, ThreadId)),
}

/// Entry point for any render with an optional argument in case the render is always diplayed in the gui
pub fn render(
    render_job: Arc<RenderJob>,
    progress_sender: Option<Sender<ProgressData>>,
) -> Result<RenderSuccess, RenderError> {
    let renderer = Renderer {
        render_job,
        progress_sender,
    };
    renderer.render()
}

impl Renderer {
    pub fn render(&self) -> Result<RenderSuccess, RenderError> {
        // Render using either progressive or batch rendering
        let render_result = {
            let inv_res = self.film().inv_resolution;

            let mut film_block_generator = FilmBlockGenerator::new(
                self.film(),
                &self.scene().sampler,
                self.render_job.preview_mode_config(),
            );

            match &self.scene().integrator {
                Integrator::Sampling(integrator) => {
                    // While the interior of the closure is the same for single and multi-threaded, we need
                    // to clone the senders for the parralel iterator
                    let result = if self.render_job.single_threaded {
                        // Single-Threaded
                        Iterator::try_for_each(
                            &mut film_block_generator,
                            |(film_block, sampler, spp)| -> Result<(), RenderError> {
                                // Render a progression for a block
                                let rendered_block = self
                                    .render_block(film_block, sampler, integrator, inv_res, spp)?;

                                self.film().merge_film_block(rendered_block);
                                #[cfg(not(feature = "gui"))]
                                self.progress_sender.as_ref().map(|sender| {
                                    sender.send(ProgressData::EndBlock((
                                        spp,
                                        std::thread::current().id(),
                                    )))
                                });

                                Ok(())
                            },
                        )
                    } else {
                        // Multi-Threaded
                        ParallelIterator::try_for_each(
                            film_block_generator,
                            |(film_block, sampler, spp)| -> Result<(), RenderError> {
                                // Render a single progression for a block
                                let rendered_block = self
                                    .render_block(film_block, sampler, integrator, inv_res, spp)?;

                                self.film().merge_film_block(rendered_block);
                                #[cfg(not(feature = "gui"))]
                                self.progress_sender.as_ref().map(|sender| {
                                    sender.send(ProgressData::EndBlock((
                                        spp,
                                        std::thread::current().id(),
                                    )))
                                });

                                Ok(())
                            },
                        )
                    };

                    if let Err(RenderError::Interrupted) = result {
                        warn!("Received interrupt signal : render incomplete.");
                        Err(RenderError::Interrupted)
                    } else {
                        Ok(RenderSuccess)
                    }
                }
            }
        };

        render_result
    }

    fn render_block<'film>(
        &self,
        mut film_block: FilmBlock<'film>,
        mut sampler: Sampler,
        integrator: &SamplingIntegrator,
        inv_res: Vector2f, // TODO:remove
        spp: usize,
    ) -> Result<FilmBlock<'film>, RenderError> {
        // Send progress info to gui
        #[cfg(feature = "gui")]
        let thread_id = std::thread::current().id();
        #[cfg(feature = "gui")]
        self.progress_sender.as_ref().map(|sender| {
            // We assume an unbounded channel hence send never blocks
            sender.send(ProgressData::StartBlock((film_block.bounds(), thread_id)))
        });

        let (x_positions, y_positions) = film_block.pixel_area_iter();
        for y in y_positions {
            for x in x_positions.clone() {
                for _ in 0..spp {
                    let pixel_pos = Point2f::new(x as Float, y as Float) + sampler.next_2d();

                    let (mut ray, ray_weight) = self.scene().sensor.sample_ray(
                        Point2f::from(pixel_pos.coords.component_mul(&inv_res)),
                        &mut sampler,
                    );

                    #[cfg(feature = "spectral")]
                    if ray.wavelength_pdf[0].is_zero() {
                        continue;
                    }

                    let radiance_estimate: Spectrum =
                        integrator.sample(&mut ray, self.scene(), &mut sampler);

                    #[cfg(feature = "spectral")]
                    {
                        let weighted_radiance_estimate =
                            (radiance_estimate * ray_weight).to_xyz(&ray.wavelengths);

                        // the ray_weight is simply 1 over the probability of the selected sampled wavelength
                        film_block.add_sample(pixel_pos, weighted_radiance_estimate, 1.0);
                    }
                    #[cfg(feature = "rgb")]
                    {
                        let weighted_radiance_estimate = (radiance_estimate * ray_weight).to_xyz();

                        // ray_weight is just one for rgb
                        film_block.add_sample(pixel_pos, weighted_radiance_estimate, 1.0);
                    }
                }

                if self.render_job.should_stop() {
                    // A last signal to wake up the receiving end
                    #[cfg(not(feature = "gui"))]
                    self.progress_sender.as_ref().map(|sender| {
                        sender.send(ProgressData::EndBlock((0, std::thread::current().id())))
                    });

                    return Err(RenderError::Interrupted);
                }
            }
        }
        // Send progress confirmation
        #[cfg(feature = "gui")]
        self.progress_sender
            .as_ref()
            .map(|sender| sender.send(ProgressData::EndBlock((spp, thread_id))));

        Ok(film_block)
    }

    pub fn scene(&self) -> &Scene {
        self.render_job.scene()
    }

    pub fn film(&self) -> &Film {
        self.render_job.film()
    }
}
