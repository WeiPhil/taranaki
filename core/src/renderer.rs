use std::{path::PathBuf, sync::Arc, thread::ThreadId, time::Instant};

use crate::{
    base::{bbox::Bbox2i, spectrum::Spectrum, vector::*, Float},
    film::{Film, FilmBlock, FilmBlockGenerator},
    integrators::{Integrator, SamplingIntegrator, SamplingIntegratorPlugin},
    renderjob::RenderJob,
    samplers::{Sampler, SamplerPlugin},
    scene::Scene,
    sensors::SensorPlugin,
};

use glutin::event_loop::EventLoopProxy;
use log::info;
use rayon::prelude::*;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering as AtomicOrdering};

pub struct Renderer {
    /// The render job to execute.
    /// We use an Arc to allow convenient read-only access from other threads
    pub render_job: Arc<RenderJob>,
    /// Indicates if the main thread requested the render to stop
    pub should_stop: Arc<AtomicBool>,
    /// A simple progress sender (number of blocks completeded * samples count per block)
    cli_progress: Option<Arc<AtomicUsize>>,
    // An optional event sender when the gui is used with the renderer
    // event_loop_proxy: Option<Arc<EventLoopProxy<TnkiEvent>>>,
}

/// Different types of events that can either be used to transmit info or
/// or handle specific errors/interrupts during rendering
#[derive(Debug)]
pub enum TnkiEvent {
    TextureUpdate(Vec<f32>),
    LoadNewScene(PathBuf),
    InProgress((Bbox2i, ThreadId)),
    BlockFinished((usize, ThreadId)),
    AddRenderJob(RenderJob),
    RenderInterrupted,
    EndRenderJob,
    StartRenderJob(Arc<RenderJob>),
    PreviewRenderJob(Arc<RenderJob>),
    RenderSuccess,
    Exit,
}

/// Entry point for any render with an optional argument in case the render is always diplayed in the gui
pub fn render(
    render_job: Arc<RenderJob>,
    should_stop: Arc<AtomicBool>,
    cli_progress: Option<Arc<AtomicUsize>>,
    proxy: Option<EventLoopProxy<TnkiEvent>>,
) -> Result<TnkiEvent, TnkiEvent> {
    let renderer = Renderer {
        render_job,
        should_stop,
        cli_progress,
    };

    renderer.render(proxy)
}

impl Renderer {
    pub fn render(&self, proxy: Option<EventLoopProxy<TnkiEvent>>) -> Result<TnkiEvent, TnkiEvent> {
        info!("Rendering... ");

        let render_time = Instant::now();

        // Render using either progressive or batch rendering
        let render_result = {
            let inv_res = self.film().inv_resolution;

            let mut film_block_generator = FilmBlockGenerator::new(
                &self.film(),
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
                            |(film_block, sampler, spp)| -> Result<(), TnkiEvent> {
                                // Render a progression for a block
                                let rendered_block = self.render_block(
                                    film_block, sampler, integrator, inv_res, spp, &proxy,
                                )?;

                                self.film().merge_film_block(rendered_block);
                                if let Some(progress) = &self.cli_progress {
                                    progress.fetch_add(spp, AtomicOrdering::Relaxed);
                                }

                                Ok(())
                            },
                        )
                    } else {
                        // Multi-Threaded
                        ParallelIterator::try_for_each_with(
                            film_block_generator,
                            proxy.clone(),
                            |proxy, (film_block, sampler, spp)| -> Result<(), TnkiEvent> {
                                // Render a single progression for a block
                                let rendered_block = self.render_block(
                                    film_block, sampler, integrator, inv_res, spp, &proxy,
                                )?;

                                self.film().merge_film_block(rendered_block);
                                if let Some(progress) = &self.cli_progress {
                                    progress.fetch_add(spp, AtomicOrdering::Relaxed);
                                }

                                Ok(())
                            },
                        )
                    };

                    if let Err(TnkiEvent::RenderInterrupted) = result {
                        warn!("Received interrupt signal : render incomplete.");
                        Err(TnkiEvent::RenderInterrupted)
                    } else {
                        Ok(TnkiEvent::RenderSuccess)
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
        // Inform the gui about the termination
        if let Some(proxy) = proxy {
            proxy.send_event(TnkiEvent::EndRenderJob).ok();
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
        proxy: &Option<EventLoopProxy<TnkiEvent>>,
    ) -> Result<FilmBlock<'film>, TnkiEvent> {
        // Send progress info
        if let Some(proxy) = proxy {
            proxy
                .send_event(TnkiEvent::InProgress((
                    film_block.bounds.clone(),
                    std::thread::current().id(),
                )))
                .ok();
        }

        for y in film_block.pixel_area.min.y..film_block.pixel_area.max.y {
            for x in film_block.pixel_area.min.x..film_block.pixel_area.max.x {
                for _ in 0..spp {
                    let pixel_pos = Point2f::new(x as Float, y as Float) + sampler.next_2d();

                    let mut ray = self.scene().sensor.sample_ray(
                        Point2f::from(pixel_pos.coords.component_mul(&inv_res)),
                        &mut sampler,
                    );

                    let radiance_estimate: Spectrum =
                        integrator.sample(&mut ray, &self.scene(), &mut sampler);

                    #[cfg(feature = "spectral")]
                    let radiance_estimate = radiance_estimate.to_xyz(&ray.wavelengths);
                    #[cfg(feature = "rgb")]
                    let radiance_estimate = radiance_estimate.to_xyz();

                    film_block.add_sample(pixel_pos, radiance_estimate, 1.0);
                }
                if self.should_stop.load(AtomicOrdering::Relaxed) {
                    return Err(TnkiEvent::RenderInterrupted);
                }
            }
        }
        // Send progress confirmation
        if let Some(proxy) = proxy {
            proxy
                .send_event(TnkiEvent::BlockFinished((spp, std::thread::current().id())))
                .ok();
        }

        Ok(film_block)
    }

    pub fn scene(&self) -> &Scene {
        &self.render_job.scene
    }

    pub fn film(&self) -> &Film {
        self.render_job.scene.sensor.film()
    }
}
