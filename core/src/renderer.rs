use std::{sync::Arc, time::Instant};

use crate::{
    base::{spectrum::Spectrum, vector::*, Float, Int},
    film::{Film, FilmBlock, FilmBlockGenerator},
    integrators::{Integrator, SamplingIntegrator, SamplingIntegratorPlugin},
    renderjob::RenderJob,
    samplers::{Sampler, SamplerPlugin},
    scene::Scene,
    sensors::SensorPlugin,
};

use crossbeam_channel::Sender;
use log::info;
use rayon::prelude::*;

#[cfg(feature = "gui")]
use std::thread::ThreadId;

#[cfg(feature = "gui")]
use crate::base::bbox::Bbox2i;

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

#[cfg(feature = "gui")]
pub enum ProgressData {
    StartBlock((Bbox2i, ThreadId)),
    EndBlock((usize, ThreadId)),
}
#[cfg(not(feature = "gui"))]
pub enum ProgressData {
    EndBlock(usize),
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
        info!("Rendering... ");

        let render_time = Instant::now();

        // Render using either progressive or batch rendering
        let render_result = {
            let inv_res = self.film().inv_resolution;

            let mut film_block_generator = FilmBlockGenerator::new(
                self.film(),
                &self.scene().sampler,
                self.film().filter.clone(),
                self.film().sampling_bounds.clone(),
                self.film().bounds.clone(),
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
                                self.progress_sender
                                    .as_ref()
                                    .map(|sender| sender.send(ProgressData::EndBlock(spp)));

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
                                self.progress_sender
                                    .as_ref()
                                    .map(|sender| sender.send(ProgressData::EndBlock(spp)));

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

        let elapsed_time = render_time.elapsed().as_secs();
        if elapsed_time > 60 {
            info!("Done in {}m{}", elapsed_time / 60, elapsed_time % 60);
        } else {
            info!("Done in {}s", elapsed_time);
        }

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
            // We assume an unbounded channel hence send never blocks.
            sender.send(ProgressData::StartBlock((
                film_block.bounds.clone(),
                thread_id,
            )))
        });

        let pixel_step = if self.render_job.preview_mode { 16 } else { 1 };

        for y in (film_block.pixel_area.min.y..film_block.pixel_area.max.y).step_by(pixel_step) {
            for x in (film_block.pixel_area.min.x..film_block.pixel_area.max.x).step_by(pixel_step)
            {
                for _ in 0..spp {
                    let pixel_pos = Point2f::new(x as Float, y as Float) + sampler.next_2d();

                    let mut ray = self.scene().sensor.sample_ray(
                        Point2f::from(pixel_pos.coords.component_mul(&inv_res)),
                        &mut sampler,
                    );

                    let radiance_estimate: Spectrum =
                        integrator.sample(&mut ray, self.scene(), &mut sampler);

                    #[cfg(feature = "spectral")]
                    let radiance_estimate = radiance_estimate.to_xyz(&ray.wavelengths);
                    #[cfg(feature = "rgb")]
                    let radiance_estimate = radiance_estimate.to_xyz();

                    if self.render_job.preview_mode {
                        // Loop over filter support and update pixel values with filtered sample contribution
                        for idx_y in 0..pixel_step {
                            for idx_x in 0..pixel_step {
                                let pixel_pos = Point2i::new(x + idx_x as Int, y + idx_y as Int);
                                if film_block.bounds.contains_inclusive(&pixel_pos) {
                                    film_block.add_contribution(
                                        Point2i::new(x + idx_x as Int, y + idx_y as Int),
                                        radiance_estimate,
                                        1.0,
                                    );
                                }
                            }
                        }
                    } else {
                        film_block.add_sample(pixel_pos, radiance_estimate, 1.0);
                    }
                }

                if self.render_job.should_stop() {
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
