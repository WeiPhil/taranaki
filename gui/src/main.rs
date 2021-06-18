use futures::executor::ThreadPool;
use std::collections::HashMap;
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
use taranaki_gui::gui::{LEFT_PANEL_MAX_WIDTH, MENU_BAR_MAX_HEIGHT};

use taranaki_gui::{
    gui::{Gui, StateConfig},
    renderframe::RenderFrame,
};

use glium::{glutin, glutin::event::Event};

fn main() {
    let render_job = parse_command_line();

    logger::init();

    info!("Running in GUI mode");

    // Create the main winit event loop and build a window
    let event_loop = glium::glutin::event_loop::EventLoop::<TnkiEvent>::with_user_event();
    let wb = glium::glutin::window::WindowBuilder::new()
        .with_inner_size(glium::glutin::dpi::LogicalSize::new(
            render_job.film().resolution.x as f32 + LEFT_PANEL_MAX_WIDTH - 4.0,
            render_job.film().resolution.y as f32 + MENU_BAR_MAX_HEIGHT,
        ))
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

    // Render texture program, and buffer
    let mut render_texture_padding = Vector2f::zeros();
    let render_texture_draw_data = RenderFrame::render_texture_program_and_index_buffer(&display);
    let mut render_texture = glium::texture::Texture2d::empty(
        &display,
        render_job.film().resolution.x as u32,
        render_job.film().resolution.y as u32,
    )
    .unwrap();
    let mut update_render_texture = true;
    let mut render_texture_update_time = Instant::now();

    // Progress quads program and index buffer
    let mut progress = 0;
    let progress_quad_draw_data = RenderFrame::progress_quad_program_and_buffers(&display);
    let mut progress_quads_transforms = HashMap::new();

    let mut state_config = StateConfig::new(vec![render_job]);
    // Uncomment for FPS count
    // let mut time = Instant::now();
    // let mut frame_count = 0;

    // Setting up style of egui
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
              let (needs_repaint, shapes) = Gui::update(
                  &display,
                  &mut egui,
                  &mut state_config,
                  &mut render_texture_padding,
                  &mut update_render_texture,
                  render_should_stop.clone(),
                  &mut progress,
                  event_loop_proxy.clone(),
                  &executor,
              );

              RenderFrame::draw(
                  &display,
                  &mut egui,
                  shapes,
                  state_config.active_film(),
                  &mut render_texture,
                  &render_texture_padding,
                  &render_texture_draw_data,
                  &progress_quad_draw_data,
                  &progress_quads_transforms,
              );

              *control_flow = if state_config.should_quit {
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
                      // TODO : Add to the list instead of killing the previous render
                      render_should_stop.store(true, AtomicOrdering::Relaxed);
                      state_config
                          .active_render_job
                          .take()
                          .map(|(_, handle)| handle.join());
                      let mut output_filename = filename.clone();
                      output_filename.set_extension("exr");
                      state_config.render_jobs.push(RenderJob::new(
                          filename,
                          output_filename,
                          false,
                      ));
                      state_config.current_render_job_idx = state_config.render_jobs.len() -1;
                  }
                  TnkiEvent::TextureUpdate(render_texture_data) => {
                      if let Some(film) = state_config.active_film() {
                          render_texture = glium::texture::Texture2d::with_format(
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
                      render_texture_update_time = Instant::now();
                      update_render_texture = true;
                      display.gl_window().window().request_redraw();
                  }
                  TnkiEvent::InProgress((bbox, thread_id)) => {
                      if let Some(film) = state_config.active_film() {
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
                          progress_quads_transforms.insert(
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
                      progress_quads_transforms.remove(&thread_id);
                      progress += samples_per_block;
                      // Check if enough time passed to update the render texture again
                      if update_render_texture
                          && render_texture_update_time.elapsed() > Duration::from_millis(34)
                      {
                          if let Some((active_render_job, _)) =
                              state_config.active_render_job.as_ref()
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
                              update_render_texture = false;
                          }
                      }

                      display.gl_window().window().request_redraw();
                  }
                  TnkiEvent::EndRenderJob => {
                      render_should_stop.store(true, AtomicOrdering::Relaxed);
                      if let Some(film) = state_config.active_film() {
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

                          render_texture = glium::texture::Texture2d::with_format(
                              &display,
                              glium::texture::RawImage2d::from_raw_rgba(
                                  texture_data,
                                  (film.resolution.x as u32, film.resolution.y as u32),
                              ),
                              glium::texture::UncompressedFloatFormat::F32F32F32F32,
                              glium::texture::MipmapsOption::NoMipmap,
                          )
                          .unwrap();

                          render_texture_update_time = Instant::now();
                          update_render_texture = true;
                          display.gl_window().window().request_redraw();
                      }
                      progress_quads_transforms.clear();
                      if let Some((ended_job, job_handle)) = state_config.active_render_job.take() {
                          if let Err(err) = job_handle.join() {
                              error!(
                                  "Something went wrong while ending the render job {:?}",
                                  err
                              );
                          }
                          // Clone the film of the ended job and keep for further saving/editting as needed
                          match Arc::try_unwrap(ended_job) {
                              Ok(mut render_job) =>{
                                  state_config.last_film = Some((*render_job.film()).clone_with_data());
                                  render_job.film_mut().clear();
                                  state_config.render_jobs.push(render_job);
                                  state_config.current_render_job_idx = state_config.render_jobs.len() -1;
                              },
                              Err(render_job) =>{
                                  warn!("Cannot put back the terminated job on the list of jobs : There are more than one reference to the completed render job");
                                  state_config.last_film = Some((*render_job.film()).clone());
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
