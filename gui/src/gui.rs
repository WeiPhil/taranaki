use futures::executor::ThreadPool;
use std::thread::ThreadId;
use std::time::{Duration, Instant};
use std::{sync::Arc, thread::JoinHandle};
use taranaki_core::base::bbox::Bbox2i;
use taranaki_core::base::logger::error;
use taranaki_core::base::vector::Vector2f;

use glium::glutin::event_loop::EventLoopProxy;
use glium::{self};

use taranaki_core::{
    base::logger::warn,
    film::Film,
    renderer::TnkiEvent,
    renderjob::{ActiveRenderJob, RenderJob},
    samplers::SamplerPlugin,
};

use crate::{renderframe::RenderFrame, tools::editor::SceneEditor};

// These are SOFT max used to estimate the offset of the framebuffer at start
const LEFT_PANEL_DEFAULT_WIDTH: f32 = 260.0;
const MENU_BAR_MAX_HEIGHT: f32 = 20.0;

pub struct Gui {
    display: glium::Display,
    egui: egui_glium::EguiGlium,
    event_loop_proxy: EventLoopProxy<TnkiEvent>,
    executor: ThreadPool,
    queued_render_jobs: Vec<RenderJob>,
    active_render_job: Option<ActiveRenderJob>,
    progress_num_blocks_samples: Option<usize>,
    scene_editor: SceneEditor,
    render_frame: RenderFrame,
    render_progress: usize,
}

impl Gui {
    pub fn new(
        mut queued_render_jobs: Vec<RenderJob>,
        display: glium::Display,
        event_loop_proxy: EventLoopProxy<TnkiEvent>,
        executor: ThreadPool,
    ) -> Self {
        let mut scene_editor = SceneEditor::new();
        let active_render_job = queued_render_jobs
            .pop()
            .map(|job| ActiveRenderJob::new(job));
        if let Some(active) = &active_render_job {
            scene_editor.set_active_render_job(&active)
        }

        // Creates the frame that will display our render
        let render_frame = RenderFrame::new(&display);

        // Setting up egui
        let egui = egui_glium::EguiGlium::new(&display);
        let mut new_style = (*egui.ctx().style()).clone();
        new_style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        egui.ctx().set_style(new_style);

        Gui {
            display,
            egui,
            event_loop_proxy,
            executor,
            queued_render_jobs,
            active_render_job,
            progress_num_blocks_samples: None,
            scene_editor,
            render_frame,
            render_progress: 0,
        }
    }

    pub fn display(&self) -> &glium::Display {
        &self.display
    }

    pub fn egui(&self) -> &egui_glium::EguiGlium {
        &self.egui
    }

    pub fn egui_mut(&mut self) -> &mut egui_glium::EguiGlium {
        &mut self.egui
    }

    pub fn update(&mut self) -> bool {
        let mut frame = self.display.draw();

        self.egui.begin_frame(&self.display);

        self.update_menu();

        self.active_render_job = self.scene_editor.update(
            self.egui.ctx(),
            self.event_loop_proxy.clone(),
            self.active_render_job.take(),
            &mut self.render_frame.render_texture_padding,
        );

        self.update_render_panel();

        let (needs_redraw, shapes) = self.egui.end_frame(&self.display);

        let film_aspect_ratio = self.active_film().and_then(|film| Some(film.aspect_ratio));
        // Draw the render frame first
        self.render_frame.draw(
            self.display.gl_window().window(),
            &mut frame,
            film_aspect_ratio,
        );

        // Then the gui on top of it
        self.egui.paint(&self.display, &mut frame, shapes);

        // And execute
        frame.finish().unwrap();

        needs_redraw
    }

    fn update_menu(&mut self) {
        egui::TopBottomPanel::top("Menu and info").show(&self.egui.ctx().clone(), |ui| {
            ui.set_max_height(MENU_BAR_MAX_HEIGHT);
            egui::menu::bar(ui, |ui| {
                ui.style_mut().spacing.item_spacing = egui::vec2(8.0, 3.0);
                egui::menu::menu(ui, "File", |ui| {
                    if ui.button(" 🗁 Open Scene ").clicked() {
                        self.open_scene();
                    }
                    if ui.button(" 💾 Save As.. ").clicked() {
                        warn!("TODO: we will need to keep the finished job to save the bitmap");
                    }
                });
                egui::menu::menu(ui, "Tools", |ui| {
                    if ui.button(" ✏ Scene Editor ").clicked() {
                        self.scene_editor.set_visible(true);
                    }
                });
                if let Some(render_job) = self.active_render_job() {
                    ui.centered_and_justified(|ui| {
                        ui.label(format!(
                            "Loaded Scene : {}",
                            render_job.scene_filename.display()
                        ));
                    });
                }
            });
            // Add a one pixel padding for esthetics
            self.render_frame.render_texture_padding.min.y =
                ui.min_rect().min.y + ui.min_rect().max.y + 1.0;
        });
    }

    fn update_render_panel(&mut self) {
        let mut is_job_running = self.active_job_running();

        let left_pannel_rect = egui::SidePanel::left("Render Panel")
            .max_width(LEFT_PANEL_DEFAULT_WIDTH)
            .resizable(false)
            .show(&self.egui.ctx().clone(), |ui| {
                ui.add_space(2.0);

                ui.horizontal(|ui| {
                    ui.set_enabled(!is_job_running);
                    ui.label("Select a scene :");
                    egui::ComboBox::from_id_source("Scene Selector")
                        .width(ui.available_width())
                        .selected_text(self.active_render_job().map_or("None", |job| {
                            &job.scene_filename.file_name().unwrap().to_str().unwrap()
                        }))
                        .show_ui(ui, |ui| {
                            let mut selected_value = 0;
                            if let Some(active_job) =
                                self.active_render_job.as_ref().map(|active| &active.job)
                            {
                                ui.selectable_value(
                                    &mut selected_value,
                                    0,
                                    active_job
                                        .scene_filename
                                        .file_name()
                                        .unwrap()
                                        .to_str()
                                        .unwrap(),
                                )
                                .on_hover_text(active_job.scene_filename.display());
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
                                self.set_active_render_job(selected_value - 1);
                            }
                        });
                    if ui.add(
                        egui::Button::new("🗑").text_color(egui::Color32::from_rgb(200, 100, 100))
                    ).on_hover_text("Removes the active scene from the list of loaded scenes").clicked(){
                        self.remove_active_render_job();
                    };
                });

                ui.group(|ui| {
                    ui.vertical_centered(|ui| {
                        ui.heading("Scene Render");
                        ui.separator();
                        ui.vertical_centered_justified(|ui| {
                            ui.vertical_centered_justified(|ui| {
                                ui.set_enabled(!is_job_running && self.active_render_job.is_some());
                                if ui.button("▶ Start").clicked() {
                                    // Clear film and set preview mode off
                                    if let Some(render_job) = self.active_render_job.as_mut().unwrap().try_job_mut()
                                    {
                                        render_job.set_preview_mode(false);
                                        render_job.film_mut().clear();
                                    } else{
                                        error!("Could not clear the film : there are more than one reference to the active job!");
                                    }

                                    self.event_loop_proxy.send_event(
                                        TnkiEvent::StartRenderJob(self.active_render_job.as_ref().unwrap().job.clone())
                                    ).ok();
                                    // The handle for the active render job is only assigned at the next frame.
                                    // For conistency we manually set the is_job_running for this frame
                                    is_job_running = true;

                                }
                            });
                            ui.vertical_centered_justified(|ui| {
                                ui.set_enabled(is_job_running);
                                if ui.button("⏹ Stop").clicked() { 
                                    self.event_loop_proxy.send_event(TnkiEvent::EndRenderJob).ok();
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

                        ui.separator();

                        // Soon with : https://github.com/emilk/egui/pull/531
                        ui.vertical(|ui|{
                            ui.set_enabled(!is_job_running && self.active_render_job.is_some());
                            ui.label("Output filename").on_hover_text("Supported formats are : exr/hdr or tiff/png/jpg/gif");
                            let mut output_filename = if let Some(active) = self.active_render_job.as_mut(){
                                active.job.output_filename.display().to_string()
                            } else{
                                String::from("no scene loaded")
                            };

                            ui.text_edit_singleline(&mut output_filename);
                            if let Some(Some(job)) = self.active_render_job.as_mut().map(|active|active.try_job_mut()){
                                job.output_filename = std::path::PathBuf::from(output_filename);
                            }
                        });
                    });
                });

                ui.separator();

                egui::CollapsingHeader::new("Render Configuration")
                    .default_open(true)
                    .show(ui, |ui| {
                        ui.set_enabled(!is_job_running);
                        if let Some(active) = self.active_render_job.as_mut() {
                            let mut samples_per_progression =
                                active.job.scene().sampler.samples_per_progression();
                            let sample_count = active.job.scene().sampler.sample_count();
                            let mut changed_sample_count = false;
                            ui.horizontal(|ui| {
                                ui.label("Samples per progression: ").on_hover_text(
                                    "Changes the number of samples per pixel used per iteration.",
                                );
                                changed_sample_count = ui
                                    .add(
                                        egui::DragValue::new(&mut samples_per_progression)
                                            .speed(0.5)
                                            .clamp_range(1..=sample_count),
                                    )
                                    .changed();
                            });
                            if !is_job_running && changed_sample_count {
                                active.set_samples_per_progression(samples_per_progression);
                            }
                        }
                    });

                ui.separator();

                ui.vertical_centered_justified(|ui| {
                    if ui.button("❌ Quit").clicked() {
                        self.event_loop_proxy.send_event(TnkiEvent::Exit).ok();
                    }
                });
            }).response.rect;

        self.render_frame.render_texture_padding.min.x =
            left_pannel_rect.max.x - left_pannel_rect.min.x + 1.0;
    }

    // Both native_dialog and rdf are multi-plateform however both have some downsides.
    // On linux system rfd uses gtk which is a huge dependency, native-dialog does not rely on gtk
    // Unfortunately, macos file-dialogs have to be asyncronous due to an issue in winit and only
    // rfd offers async file dialog
    #[cfg(target_os = "linux")]
    fn open_scene(&self) {
        let file_dialog = native_dialog::FileDialog::new()
            .add_filter("taranaki", &["tnki"])
            .show_open_single_file();
        let event_loop_proxy = self.event_loop_proxy.clone();
        self.executor.spawn_ok(async move {
            if let Ok(Some(file_handle)) = file_dialog {
                event_loop_proxy
                    .send_event(TnkiEvent::LoadNewScene(file_handle))
                    .ok();
            }
        });
    }

    #[cfg(not(target_os = "linux"))]
    fn open_scene(&self) {
        let file_dialog = rfd::AsyncFileDialog::new()
            .add_filter("taranaki", &["tnki"])
            .pick_file();
        let event_loop_proxy = self.event_loop_proxy.clone();
        self.executor.spawn_ok(async move {
            if let Some(file_handle) = file_dialog.await {
                event_loop_proxy
                    .send_event(TnkiEvent::LoadNewScene(file_handle.path().to_path_buf()))
                    .ok();
            }
        });
    }

    /// Returns a reference to current render job's film if any
    pub fn active_film(&self) -> Option<&Film> {
        self.active_render_job.as_ref().map(|job| job.film())
    }

    /// Ends the active job and write the result to disk
    pub fn end_active_render_job(&mut self) {
        if let Some(active) = self.active_render_job.as_mut() {
            if active.is_running() {
                active.end_and_join();
                active.write_bitmap();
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
        if let Some(film) = self.active_film() {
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

    /// Returns a reference to the active render job
    pub fn active_render_job(&self) -> Option<&Arc<RenderJob>> {
        self.active_render_job.as_ref().map(|active| &active.job)
    }

    pub fn active_job_running(&self) -> bool {
        self.active_render_job
            .as_ref()
            .map_or(false, |active| active.is_running())
    }

    pub fn set_active_render_job(&mut self, queued_render_job_idx: usize) {
        let new_active_render_job =
            ActiveRenderJob::new(self.queued_render_jobs.remove(queued_render_job_idx));

        if let Some(active) = self.active_render_job.take() {
            self.queued_render_jobs.push(active.unwrap_render_job());
        }

        self.scene_editor
            .set_active_render_job(&new_active_render_job);
        self.active_render_job = Some(new_active_render_job);
        self.render_frame.reset_to_black(&self.display);
    }

    pub fn set_active_render_job_handle(
        &mut self,
        handle: JoinHandle<Result<TnkiEvent, TnkiEvent>>,
    ) {
        // We only update this when we start a render to keep the last progress on screen
        if let Some(active) = self.active_render_job.as_mut() {
            self.progress_num_blocks_samples = Some(active.job.num_blocks_samples());
            active.set_handle(handle);
            // Clear progress quads
            self.render_frame.update_render_texture = true;
            self.render_progress = 0;
            self.render_frame.progress_quads_transforms.clear();
        }
    }

    pub fn remove_active_render_job(&mut self) {
        let queued_render_job = self.queued_render_jobs.pop();

        // Simply take it to remove it
        self.active_render_job.take();

        // And replace it with the next render job from the queue if available
        if let Some(render_job) = queued_render_job {
            let new_active_render_job = ActiveRenderJob::new(render_job);
            self.scene_editor
                .set_active_render_job(&new_active_render_job);
            self.active_render_job = Some(new_active_render_job);
        }
    }

    pub fn add_render_job_as_active(&mut self, render_job: RenderJob) {
        let new_active_render_job = ActiveRenderJob::new(render_job);

        if let Some(active) = self.active_render_job.take() {
            self.queued_render_jobs.push(active.unwrap_render_job());
        }

        self.scene_editor
            .set_active_render_job(&new_active_render_job);
        self.active_render_job = Some(new_active_render_job);
        self.render_frame.reset_to_black(&self.display);
    }

    pub fn add_render_job(&mut self, render_job: RenderJob) {
        self.queued_render_jobs.push(render_job);
    }
}
