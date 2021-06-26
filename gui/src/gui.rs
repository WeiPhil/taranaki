use egui_glium::EguiGlium;
use futures::executor::ThreadPool;
use std::thread::ThreadId;
use std::time::{Duration, Instant};
use std::{sync::Arc, thread::JoinHandle};
use taranaki_core::base::bbox::Bbox2i;
use taranaki_core::base::vector::Vector2f;

use glium::glutin::event_loop::EventLoopProxy;
use glium::{self};

use taranaki_core::{
    base::logger::warn,
    film::Film,
    renderer::{RenderJob, TnkiEvent},
    samplers::SamplerPlugin,
};

use crate::activerenderjob::ActiveRenderJob;
use crate::{renderframe::RenderFrame, tools::editor::SceneEditor};

// These are SOFT max used to estimate the offset of the framebuffer at start
pub const LEFT_PANEL_DEFAULT_WIDTH: f32 = 300.0;
pub const MENU_BAR_MAX_HEIGHT: f32 = 20.0;

pub struct Gui {
    queued_render_jobs: Vec<RenderJob>,
    current_render_job_idx: usize,
    active_render_job: Option<ActiveRenderJob>,
    current_render_job: Option<Arc<RenderJob>>,
    previous_film: Option<Film>,
    progress_num_blocks_samples: Option<usize>,
    scene_editor: SceneEditor,
    render_frame: RenderFrame,
    render_progress: usize,
}

impl Gui {
    pub fn new(mut queued_render_jobs: Vec<RenderJob>, display: &glium::Display) -> Self {
        let mut scene_editor = SceneEditor::new();
        let current_render_job = queued_render_jobs.pop().map(|job| Arc::new(job));
        if let Some(render_job) = current_render_job.clone() {
            scene_editor.set_current_render_job(render_job)
        }

        // Creates the frame that will display our render
        let render_frame = RenderFrame::new(display);

        Gui {
            queued_render_jobs,
            current_render_job_idx: 0,
            active_render_job: None,
            current_render_job,
            previous_film: None,
            progress_num_blocks_samples: None,
            scene_editor,
            render_frame,
            render_progress: 0,
        }
    }

    pub fn update(
        &mut self,
        display: &glium::Display,
        egui: &mut EguiGlium,
        event_loop_proxy: EventLoopProxy<TnkiEvent>,
        executor: &ThreadPool,
    ) -> bool {
        let mut frame = display.draw();

        egui.begin_frame(&display);

        self.scene_editor
            .update(egui.ctx(), event_loop_proxy.clone());

        self.update_menu(egui.ctx(), executor, event_loop_proxy.clone());

        self.update_render_panel(egui.ctx(), event_loop_proxy.clone());

        let (needs_redraw, shapes) = egui.end_frame(&display);

        let film_aspect_ratio = self.active_film().and_then(|film| Some(film.aspect_ratio));
        // Draw the render frame first
        self.render_frame
            .draw(display.gl_window().window(), &mut frame, film_aspect_ratio);

        // Then the gui on top of it
        egui.paint(display, &mut frame, shapes);

        // And execute
        frame.finish().unwrap();

        needs_redraw
    }

    fn update_menu(
        &mut self,
        ctx: &egui::CtxRef,
        executor: &ThreadPool,
        event_loop_proxy: EventLoopProxy<TnkiEvent>,
    ) {
        egui::TopBottomPanel::top("Menu and info").show(ctx, |ui| {
            ui.set_max_height(MENU_BAR_MAX_HEIGHT);
            egui::menu::bar(ui, |ui| {
                ui.style_mut().spacing.item_spacing = egui::vec2(8.0, 3.0);
                egui::menu::menu(ui, "File", |ui| {
                    ui.add_space(4.0);

                    if ui.button(" 🗁 Open Scene ").clicked() {
                        Self::open_scene(executor, event_loop_proxy);
                    }
                    ui.separator();
                    if ui.button(" 💾 Save As.. ").clicked() {
                        warn!("TODO: we will need to keep the finished job to save the bitmap");
                    }
                    ui.add_space(2.0);
                });
                egui::menu::menu(ui, "Tools", |ui| {
                    ui.add_space(4.0);
                    if ui.button(" ✏ Scene Editor ").clicked() {
                        self.scene_editor.set_visible(true);
                    }
                    ui.add_space(2.0);
                });
                if let Some(render_job) = self.active_or_current_render_job() {
                    ui.centered_and_justified(|ui| {
                        ui.label(format!(
                            "Loaded Scene : {}",
                            render_job.scene_filename.display()
                        ));
                    });
                }
            });
            // Add a one pixel padding for esthetics
            self.render_frame.render_texture_padding.y =
                ui.min_rect().min.y + ui.min_rect().max.y + 1.0;
        });
    }

    fn update_render_panel(
        &mut self,
        ctx: &egui::CtxRef,
        event_loop_proxy: EventLoopProxy<TnkiEvent>,
    ) {
        egui::SidePanel::left("Render Panel")
            .resizable(false)
            .max_width(LEFT_PANEL_DEFAULT_WIDTH)
            .show(ctx, |ui| {
                ui.add_space(2.0);

                ui.horizontal(|ui| {
                    ui.set_enabled(self.active_render_job.is_none());
                    ui.label("Select a scene :");
                    egui::ComboBox::from_id_source("Scene Selector")
                        .width(ui.available_width())
                        .selected_text(self.active_or_current_render_job().map_or("None", |job| {
                            &job.scene_filename.file_name().unwrap().to_str().unwrap()
                        }))
                        .show_ui(ui, |ui| {
                            let mut selected_value = 0;
                            if let Some(current_job) = &self.current_render_job {
                                ui.selectable_value(
                                    &mut selected_value,
                                    0,
                                    current_job
                                        .scene_filename
                                        .file_name()
                                        .unwrap()
                                        .to_str()
                                        .unwrap(),
                                )
                                .on_hover_text(current_job.scene_filename.display());
                            }
                            for (job_idx, job) in self.queued_render_jobs.iter().enumerate() {
                                ui.selectable_value(
                                    &mut selected_value,
                                    job_idx + 1,
                                    job.scene_filename.file_name().unwrap().to_str().unwrap(),
                                )
                                .on_hover_text(job.scene_filename.display());
                            }
                            if selected_value > 0 {
                                self.set_current_render_job(selected_value - 1);
                            }
                        });
                });

                ui.group(|ui| {
                    ui.vertical_centered(|ui| {
                        ui.heading("Scene Render");

                        ui.vertical_centered_justified(|ui| {
                            ui.vertical_centered_justified(|ui| {
                                ui.set_enabled(self.active_render_job.is_none());
                                if ui.button("▶ Start").clicked() {
                                    if self.active_render_job.is_none() {
                                        if let Some(current_job) = self.current_render_job.clone() {
                                            event_loop_proxy
                                                .send_event(TnkiEvent::StartRenderJob(current_job))
                                                .ok();
                                        }
                                    }
                                }
                            });
                            ui.vertical_centered_justified(|ui| {
                                ui.set_enabled(self.active_render_job.is_some());
                                if ui.button("⏹ Stop").clicked() {
                                    if self.active_render_job.is_some() {
                                        event_loop_proxy.send_event(TnkiEvent::EndRenderJob).ok();
                                    }
                                }
                            });
                        });
                    });

                    ui.vertical_centered_justified(|ui| {
                        if let Some(num_blocks_samples) = self.progress_num_blocks_samples {
                            let percentage =
                                100.0 * self.render_progress as f32 / num_blocks_samples as f32;

                            let (mut rect, _response) =
                                ui.allocate_at_least(egui::vec2(100.0, 20.0), egui::Sense::hover());
                            ui.painter().rect(
                                rect,
                                5.0,
                                egui::Color32::from_gray(64),
                                egui::Stroke::new(2.0, egui::Color32::WHITE),
                            );

                            if self.render_progress <= num_blocks_samples && percentage > 3.0 {
                                let underlying_width = rect.width();
                                rect.set_width(
                                    underlying_width * self.render_progress as f32
                                        / num_blocks_samples as f32,
                                );
                                ui.painter().rect(
                                    rect,
                                    5.0,
                                    egui::Color32::from_rgb(42, 84, 50),
                                    egui::Stroke::new(2.0, egui::Color32::WHITE),
                                );
                            }
                            ui.label(format!("⏳ Progress : {:.2}% \t", percentage));
                        } else {
                            let (rect, _response) =
                                ui.allocate_at_least(egui::vec2(100.0, 20.0), egui::Sense::hover());
                            ui.painter().rect(
                                rect,
                                5.0,
                                egui::Color32::from_gray(64),
                                egui::Stroke::new(2.0, egui::Color32::WHITE),
                            );
                            ui.label("⏳ Progress : 0.0% \t");
                        };
                    });
                });

                ui.separator();

                // egui::CollapsingHeader::new("Render Configuration")
                //     .default_open(true)
                //     .show(ui, |ui| {
                //         if let Some(render_job) =
                //             self.render_jobs.get_mut(self.current_render_job_idx)
                //         {
                //             ui.set_enabled(true);
                //             let mut samples_per_progression =
                //                 render_job.scene.sampler.samples_per_progression();
                //             let sample_count = render_job.scene.sampler.sample_count();

                //             ui.horizontal(|ui| {
                //                 ui.label("Samples per progression: ").on_hover_text(
                //                     "Changes the number of samples per pixel used per iteration.",
                //                 );
                //                 ui.add(
                //                     egui::DragValue::new(&mut samples_per_progression)
                //                         .speed(0.5)
                //                         .clamp_range(1..=sample_count),
                //                 );
                //                 render_job.set_samples_per_progression(samples_per_progression);
                //             });
                //         } else if let Some((active_job, _)) = &self.active_render_job {
                //             ui.set_enabled(false);
                //             let mut samples_per_progression =
                //                 active_job.scene.sampler.samples_per_progression();
                //             ui.horizontal(|ui| {
                //                 ui.label("Samples per progression: ");
                //                 ui.add(
                //                     egui::DragValue::new(&mut samples_per_progression).speed(0.5),
                //                 );
                //             });
                //         } else {
                //             ui.set_enabled(false);
                //         }
                //     });

                ui.separator();

                ui.vertical_centered_justified(|ui| {
                    if ui.button("❌ Quit").clicked() {
                        event_loop_proxy.send_event(TnkiEvent::Exit).ok();
                    }
                });
                self.render_frame.render_texture_padding.x =
                    ui.min_rect().min.x + ui.min_rect().max.x + 1.0;
            });
    }

    // Both native_dialog and rdf are multi-plateform however both have some downsides.
    // On linux system rfd uses gtk which is a huge dependency, native-dialog does not rely on gtk
    // Unfortunately, macos file-dialogs have to be asyncronous due to an issue in winit and only
    // rfd offers async file dialog
    #[cfg(target_os = "linux")]
    fn open_scene(executor: &ThreadPool, event_loop_proxy: EventLoopProxy<TnkiEvent>) {
        let file_dialog = native_dialog::FileDialog::new()
            .add_filter("taranaki", &["tnki"])
            .show_open_single_file();
        executor.spawn_ok(async move {
            if let Ok(Some(file_handle)) = file_dialog {
                event_loop_proxy
                    .send_event(TnkiEvent::LoadNewScene(file_handle))
                    .ok();
            }
        });
    }

    #[cfg(not(target_os = "linux"))]
    fn open_scene(executor: &ThreadPool, event_loop_proxy: EventLoopProxy<TnkiEvent>) {
        let file_dialog = rfd::AsyncFileDialog::new()
            .add_filter("taranaki", &["tnki"])
            .pick_file();
        executor.spawn_ok(async move {
            if let Some(file_handle) = file_dialog.await {
                event_loop_proxy
                    .send_event(TnkiEvent::LoadNewScene(file_handle.path().to_path_buf()))
                    .ok();
            }
        });
    }

    /// Returns a reference to current render job's film if any or the last completed one
    pub fn active_film(&self) -> Option<&Film> {
        if let Some(active_job) = &self.active_render_job {
            Some(active_job.film())
        } else if let Some(film) = &self.previous_film {
            Some(film)
        } else {
            None
        }
    }

    /// Returns a reference to current render job's film if any
    pub fn active_render_job_film(&self) -> Option<&Film> {
        self.active_render_job.as_ref().map(|job| job.film())
    }

    /// Tries to teriminate the active job and, if successful, replaces the previous film
    /// with the active one.
    /// If reuse is true the ended job is also put back on the list of jobs with a cleared film.
    pub fn end_active_render_job(&mut self, reuse: bool) {
        if let Some(mut active_render_job) = self.active_render_job.take() {
            active_render_job.take_handle().map(JoinHandle::join);

            // Clone the film of the ended job and keep for further saving/editting as needed
            match Arc::try_unwrap(active_render_job.job) {
                Ok(mut render_job) => {
                    self.previous_film = Some((*render_job.film()).clone_with_data());
                    if reuse {
                        render_job.film_mut().clear();
                        self.add_render_job_as_current(render_job);
                    }
                    // self.active_render_job = Some(ActiveRenderJob::new(Arc::new(render_job)));
                }
                Err(render_job) => {
                    if reuse {
                        warn!("Cannot put back the terminated job on the list of jobs : There are more than one reference to the ended render job");
                    }
                    self.previous_film = Some((*render_job.film()).clone());
                    // self.active_render_job = Some(ActiveRenderJob::new(render_job));
                }
            }
            // Clear progress quads
            self.render_frame.progress_quads_transforms.clear();
        }
    }

    /// Adds to the render progress and clears the progress quad of the associated thread
    pub fn add_render_progress_from_thread(
        &mut self,
        samples_per_block: usize,
        thread_id: ThreadId,
    ) {
        self.render_frame
            .progress_quads_transforms
            .remove(&thread_id);
        self.render_progress += samples_per_block;
    }

    /// Sets the render block progress for a block
    pub fn render_block_started_from_thread(&mut self, block_bounds: Bbox2i, thread_id: ThreadId) {
        if let Some(film) = self.active_render_job_film() {
            // println!("bbox {:?}",bbox);
            let extent = block_bounds.extent();
            let quad_scale = Vector2f::new(
                extent.x as f32 / film.resolution.x as f32,
                extent.y as f32 / film.resolution.y as f32,
            );
            let quad_translate = Vector2f::new(
                -1.0 + (quad_scale.x * 0.5 + block_bounds.min.x as f32 / film.resolution.x as f32)
                    * 2.0,
                -1.0 + (quad_scale.y * 0.5 + block_bounds.min.y as f32 / film.resolution.y as f32)
                    * 2.0,
            );
            #[rustfmt::skip]
            let block_transform = [
                [quad_scale.x, 0.0, 0.0, 0.0],
                [0.0, quad_scale.y, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [quad_translate.x, -quad_translate.y, 0.0, 1.0f32],
            ];
            self.render_frame
                .progress_quads_transforms
                .insert(thread_id, block_transform);
        }
    }

    pub fn update_render_frame(&mut self, render_texture: glium::texture::Texture2d) {
        self.render_frame.render_texture = render_texture;
        self.render_frame.render_texture_update_time = Instant::now();
        self.render_frame.update_render_texture = true;
    }

    pub fn should_update_render_frame(&mut self) -> Option<&Arc<RenderJob>> {
        if self.render_frame.update_render_texture
            && self.render_frame.render_texture_update_time.elapsed() > Duration::from_millis(34)
        {
            self.render_frame.update_render_texture = false;
            self.active_render_job()
        } else {
            None
        }
    }

    /// Returns a reference to the render jobs
    pub fn queued_render_jobs(&self) -> &[RenderJob] {
        &self.queued_render_jobs
    }

    pub fn active_or_current_render_job(&self) -> Option<&RenderJob> {
        if let Some(active_job) = self.active_render_job.as_ref() {
            Some(active_job.job.as_ref())
        } else if let Some(current_render_job) = self.current_render_job.as_ref() {
            Some(current_render_job)
        } else {
            None
        }
    }

    pub fn take_active_render_job(&mut self) -> Option<ActiveRenderJob> {
        self.active_render_job.take()
    }

    /// Returns a reference to the active render job
    pub fn active_render_job(&self) -> Option<&Arc<RenderJob>> {
        self.active_render_job.as_ref().map(|active| &active.job)
    }

    pub fn current_render_job(&self) -> Option<&RenderJob> {
        self.current_render_job.as_deref()
    }

    // pub fn current_render_job_mut(&mut self) -> Option<&mut RenderJob> {
    //     self.render_jobs.get_mut(self.current_render_job_idx)
    // }

    pub fn set_current_render_job(&mut self, queued_render_job_idx: usize) {
        let new_current_job = Arc::new(self.queued_render_jobs.remove(queued_render_job_idx));

        // Replace the reference in the scene editor (ideally putting down the strong reference count to 1)
        self.scene_editor
            .set_current_render_job(new_current_job.clone());
        if let Some(Ok(render_job)) = self.current_render_job.take().map(Arc::try_unwrap) {
            self.queued_render_jobs.push(render_job);
        } else {
            println!("More than one reference to the current render job could not add back to ")
        }
        self.current_render_job = Some(new_current_job);
    }

    pub fn set_active_render_job(
        &mut self,
        active_render_job: Arc<RenderJob>,
        render_job_handle: JoinHandle<()>,
    ) {
        // We only update this when we start a render to keep the last progress on screen
        self.progress_num_blocks_samples = Some(active_render_job.num_blocks_samples());
        self.active_render_job =
            Some(ActiveRenderJob::new(active_render_job).with_handle(render_job_handle));
        self.render_frame.update_render_texture = true;
        self.render_progress = 0;
        // Clear progress quads
        self.render_frame.progress_quads_transforms.clear();
    }

    pub fn add_render_job_as_current(&mut self, render_job: RenderJob) {
        let new_current_job = Arc::new(render_job);

        // Replace the reference in the scene editor (ideally putting down the strong reference count to 1)
        self.scene_editor
            .set_current_render_job(new_current_job.clone());
        if let Some(Ok(render_job)) = self.current_render_job.take().map(Arc::try_unwrap) {
            self.queued_render_jobs.push(render_job);
        } else {
            println!("More than one reference to the current render job could not add back to ")
        }
        self.current_render_job = Some(new_current_job);
    }

    pub fn add_render_job(&mut self, render_job: RenderJob) {
        self.queued_render_jobs.push(render_job);
    }
}
