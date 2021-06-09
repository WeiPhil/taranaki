use std::{path::PathBuf, sync::Arc, thread::ThreadId, time::Instant};

use crate::{
    base::{bbox::Bbox2i, bitmap::DataFormat, spectrum::Spectrum, vector::*, Float, UInt},
    film::{Film, FilmBlock, FilmBlockGenerator, BLOCK_SIZE},
    integrators::{Integrator, SamplingIntegrator, SamplingIntegratorPlugin},
    parser::TnkiParser,
    samplers::{Sampler, SamplerPlugin},
    scene::Scene,
    sensors::SensorPlugin,
};

use log::info;
use rayon::prelude::*;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering as AtomicOrdering};
use winit::event_loop::EventLoopProxy;

pub struct Renderer {
    pub render_job: RenderJob,
    /// Indicates if the main thread requested the render to stop
    pub should_stop: Arc<AtomicBool>,
    /// A simple progress sender (number of blocks completeded * samples count per block)
    cli_progress: Option<Arc<AtomicUsize>>,
    // An optional event sender when the gui is used with the renderer
    // event_loop_proxy: Option<Arc<EventLoopProxy<TnkiEvent>>>,
}

/// Different types of events that can either be used to transmit info or
/// or handle specific errors/interrupts during rendering
#[derive(Debug, Clone)]
pub enum TnkiEvent {
    TextureUpdate(Vec<f32>),
    LoadNewScene(PathBuf),
    InProgress((Bbox2i, ThreadId)),
    BlockFinished((usize, ThreadId)),
    RenderInterrupt,
    EndRenderJob,
}

#[derive(Debug, Clone)]
pub struct RenderJob {
    /// Scene filename
    pub scene_filename: PathBuf,
    /// Ouput path of the render
    pub output_filename: PathBuf,
    /// Use single threaded? (debug)
    pub scene: Scene,
    /// Film
    pub film: Arc<Film>,
    /// Use single threaded? (debug)
    pub single_threaded: bool,
    /// The number of samples per pixel per block
    pub samples_per_progression: usize,
    /// The number of block times the sample count (only used to indicate progress)
    num_blocks_samples: usize,
}

impl RenderJob {
    pub fn new(
        scene_filename: PathBuf,
        output_filename: PathBuf,
        single_threaded: bool,
        samples_per_progression: usize,
    ) -> RenderJob {
        let (scene, film) = TnkiParser::load_scene(&scene_filename);
        let samples_per_progression = samples_per_progression.min(scene.sampler.sample_count());

        // This is only used to get an estimate of the overall progress and should not be used for other purpose
        let num_blocks_samples = (film.sampling_bounds.extent().fold(1, |acc, val| {
            acc * ((val as UInt + BLOCK_SIZE - 1) / BLOCK_SIZE)
        }) * scene.sampler.sample_count() as UInt) as usize;

        RenderJob {
            scene_filename,
            output_filename,
            scene,
            film,
            single_threaded,
            samples_per_progression,
            num_blocks_samples: num_blocks_samples,
        }
    }

    pub fn clone_and_clear_film(&self) -> RenderJob {
        let cleared_film = self.film.clone_and_clear_buffer();

        RenderJob {
            scene_filename: self.scene_filename.clone(),
            output_filename: self.output_filename.clone(),
            scene: self.scene.clone(),
            film: Arc::new(cleared_film),
            single_threaded: self.single_threaded,
            samples_per_progression: self.samples_per_progression,
            num_blocks_samples: self.num_blocks_samples,
        }
    }

    pub fn set_testing(&mut self, test_value: Float) {
        use crate::shapes::ShapePlugin;
        for shape in self.scene.kdtree.shapes() {
            // println!(
            //     "strong : {}, weak : {}",
            //     Arc::strong_count(shape),
            //     Arc::weak_count(shape),
            // );
            let mut_shape = unsafe { Arc::get_mut_unchecked(shape) };

            println!(
                "bsdf : strong : {}, weak : {}",
                Arc::strong_count(mut_shape.get_bsdf_mut()),
                Arc::weak_count(mut_shape.get_bsdf_mut()),
            );

            let mut_bsdf = Arc::get_mut(mut_shape.get_bsdf_mut()).unwrap();

            println!("{:?}", mut_bsdf);
        }
    }

    pub fn num_blocks_samples(&self) -> usize {
        self.num_blocks_samples
    }

    pub fn set_output_filename(&mut self, output_filename: PathBuf) {
        self.output_filename = output_filename;
    }
}

/// Entry point for any render with an optional argument in case the render is always diplayed in the gui
pub fn render(
    render_job: RenderJob,
    should_stop: Arc<AtomicBool>,
    cli_progress: Option<Arc<AtomicUsize>>,
    proxy: Option<EventLoopProxy<TnkiEvent>>,
) {
    let renderer = Renderer {
        render_job,
        should_stop,
        cli_progress,
    };

    renderer.render(proxy);
}

impl Renderer {
    pub fn render(&self, proxy: Option<EventLoopProxy<TnkiEvent>>) {
        info!("Rendering... ");

        let render_time = Instant::now();

        // Render using either progressive or batch rendering
        let mut bitmap = {
            let inv_res = self.film().inv_resolution;

            let samples_per_progression = self.render_job.samples_per_progression;

            let mut film_block_generator = FilmBlockGenerator::new(
                &self.film(),
                &self.scene().sampler,
                self.film().filter.clone(),
                self.film().sampling_bounds.clone(),
                self.film().bounds.clone(),
                samples_per_progression,
            );

            match &self.scene().integrator {
                Integrator::Sampling(integrator) => {
                    // While the interior of the closure is the same for single and multi-threaded, we need
                    // to clone the senders for the parralel iterator
                    let result = if self.render_job.single_threaded {
                        // Single-Threaded
                        Iterator::try_for_each(
                            &mut film_block_generator,
                            |(film_block, sampler)| -> Result<(), TnkiEvent> {
                                // Render a progression for a block
                                let rendered_block = self.render_block(
                                    film_block,
                                    sampler,
                                    integrator,
                                    inv_res,
                                    samples_per_progression,
                                    &proxy,
                                )?;

                                self.film().merge_film_block(rendered_block);
                                if let Some(progress) = &self.cli_progress {
                                    progress.fetch_add(
                                        samples_per_progression,
                                        AtomicOrdering::Relaxed,
                                    );
                                }

                                Ok(())
                            },
                        )
                    } else {
                        // Multi-Threaded
                        ParallelIterator::try_for_each_with(
                            film_block_generator,
                            proxy.clone(),
                            |proxy, (film_block, sampler)| -> Result<(), TnkiEvent> {
                                // Render a single progression for a block
                                let rendered_block = self.render_block(
                                    film_block,
                                    sampler,
                                    integrator,
                                    inv_res,
                                    samples_per_progression,
                                    &proxy,
                                )?;

                                self.film().merge_film_block(rendered_block);
                                if let Some(progress) = &self.cli_progress {
                                    progress.fetch_add(
                                        samples_per_progression,
                                        AtomicOrdering::Relaxed,
                                    );
                                }

                                Ok(())
                            },
                        )
                    };

                    if let Err(TnkiEvent::RenderInterrupt) = result {
                        warn!("Received interrupt signal : writing partial result to disk.")
                    };

                    self.film().create_bitmap_from_film()
                }
            }
        };

        let elapsed_time = render_time.elapsed().as_secs();
        if elapsed_time > 60 {
            info!("Done in {}m{}", elapsed_time / 60, elapsed_time % 60);
        } else {
            info!("Done in {}s", elapsed_time);
        }

        info!("Writting {:?} to disk...", self.render_job.output_filename);

        bitmap.write(
            &self.render_job.output_filename,
            DataFormat::Auto == self.film().output_format,
        );

        // Inform the gui about the termination
        if let Some(proxy) = proxy {
            proxy.send_event(TnkiEvent::EndRenderJob).ok();
        }

        info!("Done!");
    }

    fn render_block<'film>(
        &self,
        mut film_block: FilmBlock<'film>,
        mut sampler: Sampler,
        integrator: &SamplingIntegrator,
        inv_res: Vector2f, // TODO:remove
        samples_per_progression: usize,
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
                for _ in 0..samples_per_progression {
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
                    return Err(TnkiEvent::RenderInterrupt);
                }
            }
        }
        // Send progress confirmation
        if let Some(proxy) = proxy {
            proxy
                .send_event(TnkiEvent::BlockFinished((
                    samples_per_progression,
                    std::thread::current().id(),
                )))
                .ok();
        }

        Ok(film_block)
    }

    pub fn scene(&self) -> &Scene {
        &self.render_job.scene
    }

    pub fn film(&self) -> &Arc<Film> {
        &self.render_job.film
    }
}
