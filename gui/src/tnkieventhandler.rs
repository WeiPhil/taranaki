use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};

use futures::executor::ThreadPool;
use glium::{glutin::event_loop::ControlFlow, glutin::event_loop::EventLoopProxy, Display};
use taranaki_core::{
    base::{
        logger::{error, warn},
        vector::Vector2f,
    },
    renderer::{render, RenderJob, TnkiEvent},
};

use crate::gui::Gui;

pub struct TnkiEventHandler {
    event_loop_proxy: EventLoopProxy<TnkiEvent>,
    render_should_stop: Arc<AtomicBool>,
}

impl TnkiEventHandler {
    pub fn new(
        event_loop_proxy: EventLoopProxy<TnkiEvent>,
        render_should_stop: Arc<AtomicBool>,
    ) -> TnkiEventHandler {
        TnkiEventHandler {
            event_loop_proxy,
            render_should_stop,
        }
    }

    pub fn handle_gui_event(
        &self,
        tnki_event: TnkiEvent,
        executor: &ThreadPool,
        gui: &mut Gui,
        display: &Display,
        control_flow: &mut ControlFlow,
    ) {
        match tnki_event {
            TnkiEvent::LoadNewScene(filename) => {
                let mut output_filename = filename.clone();
                output_filename.set_extension("exr");
                let event_loop_proxy = self.event_loop_proxy.clone();
                executor.spawn_ok(async move {
                    event_loop_proxy
                        .send_event(TnkiEvent::AddRenderJob(RenderJob::new(
                            filename,
                            output_filename,
                            false,
                        )))
                        .ok();
                });
            }
            TnkiEvent::AddRenderJob(render_job) => {
                if gui.active_render_job().is_none() {
                    gui.add_render_job_as_current(render_job);
                } else {
                    gui.add_render_job(render_job);
                }
            }
            TnkiEvent::TextureUpdate(render_texture_data) => {
                if let Some(film) = gui.active_film() {
                    gui.render_frame.render_texture = glium::texture::Texture2d::with_format(
                        display,
                        glium::texture::RawImage2d::from_raw_rgba(
                            render_texture_data,
                            (film.resolution.x as u32, film.resolution.y as u32),
                        ),
                        glium::texture::UncompressedFloatFormat::F32F32F32F32,
                        glium::texture::MipmapsOption::NoMipmap,
                    )
                    .unwrap();
                }
                gui.render_frame.render_texture_update_time = Instant::now();
                gui.render_frame.update_render_texture = true;
                display.gl_window().window().request_redraw();
            }
            TnkiEvent::InProgress((bbox, thread_id)) => {
                if let Some(film) = gui.active_film() {
                    // println!("bbox {:?}",bbox);
                    let extent = bbox.extent();
                    let quad_scale = Vector2f::new(
                        extent.x as f32 / film.resolution.x as f32,
                        extent.y as f32 / film.resolution.y as f32,
                    );
                    let quad_translate = Vector2f::new(
                        -1.0 + (quad_scale.x * 0.5 + bbox.min.x as f32 / film.resolution.x as f32)
                            * 2.0,
                        -1.0 + (quad_scale.y * 0.5 + bbox.min.y as f32 / film.resolution.y as f32)
                            * 2.0,
                    );
                    #[rustfmt::skip]
                        gui.render_frame.progress_quads_transforms.insert(
                            thread_id,
                            [
                                [quad_scale.x, 0.0, 0.0, 0.0],
                                [0.0, quad_scale.y, 0.0, 0.0],
                                [0.0, 0.0, 1.0, 0.0],
                                [quad_translate.x, -quad_translate.y, 0.0, 1.0f32],
                            ],
                        );

                    display.gl_window().window().request_redraw();
                }
            }
            TnkiEvent::BlockFinished((samples_per_block, thread_id)) => {
                gui.render_frame
                    .progress_quads_transforms
                    .remove(&thread_id);
                gui.render_progress += samples_per_block;
                // Check if enough time passed to update the render texture again
                if gui.render_frame.update_render_texture
                    && gui.render_frame.render_texture_update_time.elapsed()
                        > Duration::from_millis(34)
                {
                    if let Some(active_render_job) = gui.active_render_job() {
                        let event_loop_proxy = self.event_loop_proxy.clone();
                        let active_render_job_ref = active_render_job.clone();
                        executor.spawn_ok(async move {
                            let texture_data = active_render_job_ref
                                .film()
                                .pixel_data()
                                .iter()
                                .flat_map(|pixel| match pixel.try_read() {
                                    Some(pix_mut) => vec![
                                        pix_mut.radiance_estimate.x as f32,
                                        pix_mut.radiance_estimate.y as f32,
                                        pix_mut.radiance_estimate.z as f32,
                                        pix_mut.filter_weights as f32,
                                    ],
                                    _ => vec![0.0, 0.0, 0.0, 0.0],
                                })
                                .collect::<Vec<f32>>();

                            event_loop_proxy
                                .send_event(TnkiEvent::TextureUpdate(texture_data))
                                .ok();
                        });
                        gui.render_frame.update_render_texture = false;
                    }
                }

                display.gl_window().window().request_redraw();
            }
            TnkiEvent::StartRenderJob(render_job) => {
                // Make sure we reset the stop flag
                self.render_should_stop.store(false, Ordering::Relaxed);

                let active_render_job = Arc::new(render_job);
                let render_should_stop = self.render_should_stop.clone();
                let event_loop_proxy = self.event_loop_proxy.clone();

                // Clone the needed references
                let render_job = active_render_job.clone();
                let render_job_handle = std::thread::spawn(move || {
                    render(render_job, render_should_stop, None, Some(event_loop_proxy));
                });

                gui.set_active_render_job(active_render_job, render_job_handle);
            }
            TnkiEvent::EndRenderJob => {
                self.render_should_stop.store(true, Ordering::Relaxed);
                if let Some(film) = gui.active_film() {
                    // Do a last (blocking) read of the film without try_lock
                    // to guarantee a correct framebuffer
                    let texture_data = film
                        .pixel_data()
                        .iter()
                        .flat_map(|pixel| {
                            let pixel = pixel.read();
                            vec![
                                pixel.radiance_estimate.x as f32,
                                pixel.radiance_estimate.y as f32,
                                pixel.radiance_estimate.z as f32,
                                pixel.filter_weights as f32,
                            ]
                        })
                        .collect::<Vec<f32>>();

                    gui.render_frame.render_texture = glium::texture::Texture2d::with_format(
                        display,
                        glium::texture::RawImage2d::from_raw_rgba(
                            texture_data,
                            (film.resolution.x as u32, film.resolution.y as u32),
                        ),
                        glium::texture::UncompressedFloatFormat::F32F32F32F32,
                        glium::texture::MipmapsOption::NoMipmap,
                    )
                    .unwrap();

                    gui.render_frame.render_texture_update_time = Instant::now();
                    gui.render_frame.update_render_texture = true;
                    display.gl_window().window().request_redraw();
                }
                gui.render_frame.progress_quads_transforms.clear();
                if let Some((ended_job, job_handle)) = gui.take_active_render_job() {
                    if let Err(err) = job_handle.join() {
                        error!("Something went wrong while ending the render job {:?}", err);
                    }
                    // Clone the film of the ended job and keep for further saving/editting as needed
                    match Arc::try_unwrap(ended_job) {
                        Ok(mut render_job) => {
                            gui.last_film = Some((*render_job.film()).clone_with_data());
                            render_job.film_mut().clear();
                            gui.add_render_job_as_current(render_job);
                        }
                        Err(render_job) => {
                            warn!("Cannot put back the terminated job on the list of jobs : There are more than one reference to the completed render job");
                            gui.last_film = Some((*render_job.film()).clone());
                        }
                    }
                }
            }
            TnkiEvent::Exit => {
                self.render_should_stop.store(true, Ordering::Relaxed);
                gui.take_active_render_job()
                    .map(|(_, handle)| handle.join());
                *control_flow = ControlFlow::Exit;
            }
            TnkiEvent::RenderInterrupt => (),
        }
    }
}
