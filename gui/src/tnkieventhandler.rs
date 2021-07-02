use futures::executor::ThreadPool;
use glium::{glutin::event_loop::ControlFlow, glutin::event_loop::EventLoopProxy};
use taranaki_core::{
    renderer::{render, TnkiEvent},
    renderjob::RenderJob,
};

use crate::gui::Gui;

pub struct TnkiEventHandler {
    event_loop_proxy: EventLoopProxy<TnkiEvent>,
    executor: ThreadPool,
}

impl TnkiEventHandler {
    pub fn new(
        event_loop_proxy: EventLoopProxy<TnkiEvent>,
        executor: ThreadPool,
    ) -> TnkiEventHandler {
        TnkiEventHandler {
            event_loop_proxy,
            executor,
        }
    }

    pub fn handle_gui_event(
        &self,
        tnki_event: TnkiEvent,
        gui: &mut Gui,
        control_flow: &mut ControlFlow,
    ) {
        match tnki_event {
            TnkiEvent::LoadNewScene(filename) => {
                let mut output_filename = filename.clone();
                output_filename.set_extension("exr");
                let event_loop_proxy = self.event_loop_proxy.clone();
                self.executor.spawn_ok(async move {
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
                if !gui.active_job_running() {
                    gui.add_render_job_as_active(render_job);
                } else {
                    gui.add_render_job(render_job);
                }
            }
            TnkiEvent::TextureUpdate(render_texture_data) => {
                if let Some(film) = gui.active_film() {
                    if render_texture_data.len()
                        == (film.resolution.x * film.resolution.y * 4) as usize
                    {
                        let render_texture = glium::texture::Texture2d::with_format(
                            gui.display(),
                            glium::texture::RawImage2d::from_raw_rgba(
                                render_texture_data,
                                (film.resolution.x as u32, film.resolution.y as u32),
                            ),
                            glium::texture::UncompressedFloatFormat::F32F32F32F32,
                            glium::texture::MipmapsOption::NoMipmap,
                        )
                        .unwrap();
                        gui.update_render_frame(render_texture);
                    } else if !gui.preview_mode() {
                        // We only panic if not in preview mode, udpdates
                        // can be slower than the change in resolution in that case
                        panic!("Texture data size mismatch");
                    }
                }

                gui.display().gl_window().window().request_redraw();
            }
            TnkiEvent::InProgress((bbox, thread_id)) => {
                gui.render_block_started_from_thread(bbox, thread_id);
                gui.display().gl_window().window().request_redraw();
            }
            TnkiEvent::BlockFinished((samples_per_block, thread_id)) => {
                gui.add_render_progress_from_thread(samples_per_block, thread_id);

                // Check if enough time passed to update the render texture again
                if let Some(active_render_job) = gui.should_update_render_frame() {
                    let event_loop_proxy = self.event_loop_proxy.clone();
                    let active_render_job_ref = active_render_job.clone();
                    self.executor.spawn_ok(async move {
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
                }

                gui.display().gl_window().window().request_redraw();
            }
            TnkiEvent::StartRenderJob(render_job) => {
                // Make sure we reset the stop flag
                render_job.set_should_stop(false);
                gui.reset_progress();

                let event_loop_proxy = self.event_loop_proxy.clone();

                let render_job_handle =
                    std::thread::spawn(move || render(render_job, None, Some(event_loop_proxy)));
                gui.set_active_render_job_handle(render_job_handle);
            }
            TnkiEvent::EndRenderJob => {
                gui.end_active_render_job();

                if let Some(active_render_job) = gui.active_render_job() {
                    let event_loop_proxy = self.event_loop_proxy.clone();
                    let active_render_job_ref = active_render_job.clone();
                    // Do a last (blocking) read of the film without try_lock
                    self.executor.spawn_ok(async move {
                        let texture_data = active_render_job_ref
                            .film()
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

                        event_loop_proxy
                            .send_event(TnkiEvent::TextureUpdate(texture_data))
                            .ok();
                    });
                }

                gui.display().gl_window().window().request_redraw();
            }
            TnkiEvent::Exit => {
                gui.end_active_render_job();
                *control_flow = ControlFlow::Exit;
            }
            TnkiEvent::RenderInterrupted => todo!(),
            TnkiEvent::RenderSuccess => todo!(),
        }
    }
}
