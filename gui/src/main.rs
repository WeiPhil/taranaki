use futures::executor::ThreadPool;  
use std::{
    sync::Arc,
    sync::{atomic::AtomicBool, atomic::Ordering as AtomicOrdering},
    time::{Duration, Instant},
};
use taranaki_cli::cliparsing::parse_command_line;
use taranaki_core::{
    base::logger::{self, error, info, warn},
    base::vector::Vector2f,
    renderer::{RenderJob, TnkiEvent},
};

use taranaki_gui::{
    gui::Gui, 
};

use glium::{glutin, glutin::event::Event};

fn main() {
    let render_job = parse_command_line(false);

    logger::init();

    info!("Running in GUI mode");

    // Create the main winit event loop and build a window
    let event_loop = glium::glutin::event_loop::EventLoop::<TnkiEvent>::with_user_event();
    let wb = glium::glutin::window::WindowBuilder::new()
        .with_inner_size(glium::glutin::dpi::LogicalSize::new(1280, 760))
        .with_title("Taranaki");
    // Create the opengl context
    let cb = glium::glutin::ContextBuilder::new()
        .with_depth_buffer(0)
        .with_srgb(true)
        .with_stencil_buffer(0)
        .with_vsync(true);
    // Build the Display with the given window and OpenGL context parameters and register the
    // window with the events_loop.
    let display = glium::Display::new(wb, cb, &event_loop).unwrap();

    let render_should_stop = Arc::new(AtomicBool::new(false));

    let ctrlhandler_should_stop = render_should_stop.clone();

    ctrlc::set_handler(move || {
        ctrlhandler_should_stop.store(true, AtomicOrdering::Relaxed);
    })
    .unwrap();

    let initial_render_jobs = if let Some(render_job) = render_job {
        vec![render_job]
    } else {
        Vec::new()
    };

    // Create the main 
    let mut gui = Gui::new(initial_render_jobs,&display);
    
    // Uncomment for FPS count
    // let mut time = Instant::now();
    // let mut frame_count = 0;

    // Setting up egui
    let mut egui = egui_glium::EguiGlium::new(&display);
    let mut new_style = (*egui.ctx().style()).clone();
    new_style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    egui.ctx().set_style(new_style);

    // Async Executor setup
    let executor = ThreadPool::new().unwrap();
    let event_loop_proxy = event_loop.create_proxy();

    event_loop.run(move |event, _, control_flow| {
          // Uncomment for FPS count
          // frame_count = frame_count + 1;
          // if time.elapsed().as_secs_f32() >= 1.0 {
          //     println!("FPS : {}", frame_count);
          //     time = Instant::now();
          //     frame_count = 0;
          // }

          let mut update_and_draw = || {
              let needs_repaint= gui.update(
                  &display, 
                  &mut egui, 
                  render_should_stop.clone(), 
                  event_loop_proxy.clone(),
                  &executor,
              );

              *control_flow = if gui.should_quit {
                  glutin::event_loop::ControlFlow::Exit
              } else if needs_repaint {
                  display.gl_window().window().request_redraw();
                  glutin::event_loop::ControlFlow::Poll
              } else {
                  glutin::event_loop::ControlFlow::Wait
              };
          };

          match event {
              // Platform-dependent event handlers to workaround a winit bug
              // See: https://github.com/rust-windowing/winit/issues/987
              // See: https://github.com/rust-windowing/winit/issues/1619
              Event::RedrawEventsCleared if cfg!(windows) => update_and_draw(),
              Event::RedrawRequested(_) if !cfg!(windows) => update_and_draw(),

              Event::WindowEvent { event, .. } => {
                  egui.on_event(event, control_flow);
                  display.gl_window().window().request_redraw(); // TODO: ask egui if the events warrants a repaint instead
              }
              Event::UserEvent(tnki_event) => match tnki_event {
                  TnkiEvent::LoadNewScene(filename) => {
                    let mut output_filename = filename.clone();
                    output_filename.set_extension("exr");
                    let event_loop_proxy = event_loop_proxy.clone();
                    executor.spawn_ok(async move {
                        event_loop_proxy.send_event(
                            TnkiEvent::AddRenderJob(RenderJob::new(filename,output_filename,false))
                        ).ok();
                    });
                  }
                  TnkiEvent::AddRenderJob(render_job) => {
                      if gui.active_render_job().is_none(){
                        gui.add_render_job_as_current(render_job);
                      }else{
                        gui.add_render_job(render_job);
                      }
                    
                  }
                  TnkiEvent::TextureUpdate(render_texture_data) => {
                      if let Some(film) = gui.active_film() {
                          gui.render_frame.render_texture = glium::texture::Texture2d::with_format(
                              &display,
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
                              -1.0 + (quad_scale.x * 0.5
                                  + bbox.min.x as f32 / film.resolution.x as f32)
                                  * 2.0,
                              -1.0 + (quad_scale.y * 0.5
                                  + bbox.min.y as f32 / film.resolution.y as f32)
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
                      gui.render_frame.progress_quads_transforms.remove(&thread_id);
                      gui.render_progress += samples_per_block;
                      // Check if enough time passed to update the render texture again
                      if gui.render_frame.update_render_texture
                          && gui.render_frame.render_texture_update_time.elapsed() > Duration::from_millis(34)
                      {
                          if let Some(active_render_job) = gui.active_render_job()
                          {
                              let event_loop_proxy = event_loop_proxy.clone();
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
                  TnkiEvent::EndRenderJob => {
                      render_should_stop.store(true, AtomicOrdering::Relaxed);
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
                              &display,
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
                              error!(
                                  "Something went wrong while ending the render job {:?}",
                                  err
                              );
                          }
                          // Clone the film of the ended job and keep for further saving/editting as needed
                          match Arc::try_unwrap(ended_job) {
                              Ok(mut render_job) =>{
                                  gui.last_film = Some((*render_job.film()).clone_with_data());
                                  render_job.film_mut().clear();
                                  gui.add_render_job_as_current(render_job);
                              },
                              Err(render_job) =>{
                                  warn!("Cannot put back the terminated job on the list of jobs : There are more than one reference to the completed render job");
                                  gui.last_film = Some((*render_job.film()).clone());
                              }
                          }

                      }
                  }
                  _ => {}
              },

              _ => (),
          }
      });
}
