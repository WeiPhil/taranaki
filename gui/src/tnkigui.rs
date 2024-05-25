use egui::mutex::Mutex;
use futures::executor::ThreadPool;
use std::{path::PathBuf, sync::Arc, time::Duration};
use taranaki_core::{
    base::{
        bitmap::DataFormat,
        logger::{error, info},
    },
    film::aov::AovInterface,
    renderjob::{ProgressReport, RenderError, RenderSuccess},
    scene::SceneConfig,
};

use egui_glow::egui_winit::winit::event_loop::EventLoopProxy;
use egui_glow::glow;

use taranaki_core::{
    base::logger::warn,
    film::Film,
    renderjob::{ActiveRenderJob, RenderJob},
};

use crate::{
    renderframe::RenderFrame,
    tnkieventhandler::TnkiEvent,
    tools::{editor::SceneEditor, flycam::FlyCam},
};

pub struct TnkiGui {
    gl: Arc<glow::Context>,
    event_loop_proxy: egui::mutex::Mutex<EventLoopProxy<TnkiEvent>>,
    executor: ThreadPool,
    queued_render_jobs: Vec<RenderJob>,
    active_render_job: Option<ActiveRenderJob>,
    scene_editor: SceneEditor,
    render_frame: Arc<Mutex<RenderFrame>>,
    render_progress: f32,
    display_block_progress: bool,
    displayed_aov_channel: i32,
    flycam: FlyCam,
}

impl TnkiGui {
    pub fn new(
        mut queued_render_jobs: Vec<RenderJob>,
        gl: Arc<glow::Context>,
        event_loop_proxy: egui::mutex::Mutex<EventLoopProxy<TnkiEvent>>,
        executor: ThreadPool,
    ) -> Self {
        let scene_editor = SceneEditor::new(event_loop_proxy.clone());
        let active_render_job = queued_render_jobs.pop().map(ActiveRenderJob::new);

        // Creates the frame that will display our render
        let render_frame = Arc::new(Mutex::new(RenderFrame::new(&gl)));

        TnkiGui {
            gl,
            event_loop_proxy,
            executor,
            queued_render_jobs,
            active_render_job,
            scene_editor,
            render_frame,
            render_progress: 0.0,
            display_block_progress: true,
            displayed_aov_channel: -1,
            flycam: FlyCam::new(),
        }
    }

    pub fn update_and_run(
        &mut self,
        egui: &mut egui_glow::EguiGlow,
        window: &egui_glow::egui_winit::winit::window::Window,
    ) {
        egui.run(window, |ctx| {
            let progress_made = self.update_render_progress();

            self.update_menu(ctx);

            self.update_render_panel(ctx);

            self.active_render_job = self.scene_editor.update(
                ctx,
                self.active_render_job.take(),
                &self.executor,
                &mut self.render_progress,
            );

            self.update_central_view(ctx);

            if progress_made {
                self.lazy_render_frame_update();
            }
        });
    }

    fn update_menu(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("Menu and info").show(ctx, |ui| {
            ui.add_space(1.0);
            egui::menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button(" 🗋 New Empty Scene ").clicked() {
                        self.event_loop_proxy
                            .lock()
                            .send_event(TnkiEvent::AddRenderJob(Box::new(
                                RenderJob::new_from_config(
                                    SceneConfig::default(),
                                    "./empty_scene.exr",
                                    false,
                                ),
                            )))
                            .ok();
                    }
                    if ui.button(" 🗁 Open Scene ").clicked() {
                        self.open_scene();
                    }
                    ui.separator();
                    ui.scope(|ui| {
                        ui.set_enabled(self.active_render_job.is_some());
                        if ui.button(" 🖹 Save Scene As.. ").clicked() {
                            self.save_scene();
                        }
                        if ui.button(" 🖻 Save Image As.. ").clicked() {
                            self.save_bitmap();
                        }
                    });
                });
                ui.menu_button("Tools", |ui| {
                    ui.set_enabled(self.active_render_job.is_some());

                    if ui.button(" ✏ Scene Editor ").clicked() {
                        self.scene_editor.set_visible(!self.scene_editor.visible());
                    }
                });
                if let Some(active) = self.active_render_job.as_ref() {
                    ui.centered_and_justified(|ui| {
                        ui.label(format!(
                            "Loaded Scene : {}",
                            active.scene_filename().display()
                        ));
                    });
                }
            });
        });
    }

    fn update_render_panel(&mut self, ctx: &egui::Context) {
        let mut is_job_running = self.active_render_job_running();

        egui::SidePanel::left("Render Panel")
            // .max_width(LEFT_PANEL_DEFAULT_WIDTH)
            .resizable(true)
            .show(ctx, |ui| {
                ui.add_space(2.0);

                ui.horizontal(|ui| {
                    ui.set_enabled(!is_job_running);
                    ui.label("Select a scene ");
                    egui::ComboBox::from_id_source("Scene Selector")
                        .selected_text(self.active_render_job.as_ref().map_or("None", |active| {
                            active
                                .scene_filename()
                                .file_name()
                                .unwrap()
                                .to_str()
                                .unwrap()
                        }))
                        .show_ui(ui, |ui| {
                            let mut selected_value = 0;
                            if let Some(active) = self.active_render_job.as_ref() {
                                ui.selectable_value(
                                    &mut selected_value,
                                    0,
                                    active
                                        .scene_filename()
                                        .file_name()
                                        .unwrap()
                                        .to_str()
                                        .unwrap(),
                                )
                                .on_hover_text(active.scene_filename().to_str().unwrap());
                            }
                            for (job_idx, job) in self.queued_render_jobs.iter().enumerate() {
                                if let Some(config) = job.scene_config() {
                                    ui.selectable_value(
                                        &mut selected_value,
                                        job_idx + 1,
                                        config.filename.file_name().unwrap().to_str().unwrap(),
                                    )
                                    .on_hover_text(config.filename.to_str().unwrap());
                                }
                            }
                            if selected_value > 0 {
                                self.set_active_render_job(selected_value - 1);
                            }
                        });

                    if ui
                        .add(egui::Button::new(
                            egui::RichText::new("🗑").color(egui::Color32::from_rgb(200, 100, 100)),
                        ))
                        .on_hover_text("Removes the active scene from the list of loaded scenes")
                        .clicked()
                    {
                        self.remove_active_render_job();
                    };
                    if ui
                        .button("⟳")
                        .on_hover_text("Reload the active scene from disk")
                        .clicked()
                    {
                        if let Some(active) = self.active_render_job.take() {
                            self.event_loop_proxy
                                .lock()
                                .send_event(TnkiEvent::AddRenderJob(Box::new(RenderJob::new(
                                    active.scene_filename(),
                                    active.output_filename(),
                                    active.is_single_threaded(),
                                ))))
                                .ok();
                        }
                        self.remove_active_render_job();
                    }
                });

                ui.group(|ui| {
                    ui.vertical_centered(|ui| {
                        ui.heading("📺 Scene Render");
                        ui.separator();
                        ui.vertical_centered_justified(|ui| {
                            let valid_scene = self
                                .active_render_job
                                .as_ref()
                                .map_or(false, |active| active.scene().valid());

                            if !(valid_scene || self.active_render_job().is_none()) {
                                ui.colored_label(
                                    egui::Color32::from_rgb(200, 100, 100),
                                    "🔨 Incomplete Scene 🔨",
                                )
                                .on_hover_text("You need at least one emitter and a shape");
                            }
                            ui.scope(|ui| {
                                ui.set_enabled(!is_job_running && valid_scene && !self.preview_mode());
                                if ui.button("▶ Start").on_disabled_hover_text("A render job is already running or the scene is invalid").clicked()
                                {
                                    // Clear film and set preview mode off
                                    if let Some(active) = self.active_render_job.as_mut() {
                                        if let Some(render_job) = active.try_job_mut() {
                                            render_job.set_preview_mode_config(None);
                                            render_job.film_mut().clear();
                                        } else {
                                            error!("Could not clear the film : there are more than one reference to the active job!");
                                        }
                                        self.render_frame.lock().clear(&self.gl);
                                        self.render_progress = 0.0;
                                        active.set_running(true);
                                        let (render_job,sender) = active.spawn_render_job();
                                        let event_loop_proxy = self.event_loop_proxy.clone();
                                        self.executor.spawn_ok(async move {
                                            info!("Rendering... ");
                                            match render_job.render( sender) {
                                                Ok(RenderSuccess) => {
                                                    event_loop_proxy
                                                        .lock()
                                                        .send_event(TnkiEvent::RenderJobEnd(true))
                                                        .ok();
                                                }
                                                Err(RenderError::Interrupted) => {
                                                    warn!("The render was interrupted");
                                                    event_loop_proxy
                                                        .lock().send_event(TnkiEvent::RenderJobEnd(true))
                                                        .ok();
                                                }
                                            }
                                        });
                                        is_job_running = true;
                                    }
                                }
                            });
                            ui.scope(|ui| {
                                ui.set_enabled(is_job_running);
                                if ui.button("⏹ Stop").clicked() {
                                    // In very rare cases one might kill a job while a texture has not be processed
                                    // Setting this to true avoids any possible problem
                                    self.render_frame.lock().update_render_texture = true;
                                    if self.preview_mode(){
                                        self.scene_editor.stop_preview(self.active_render_job.as_mut());
                                    }else if let Some(active) = self.active_render_job.as_mut() {
                                        active.interrupt();
                                    }
                                }
                            });
                        });
                    });

                    ui.vertical_centered_justified(|ui| {
                        if let Some(active) =  self.active_render_job.as_ref(){
                            let (mut rect, _response) =
                                ui.allocate_at_least(egui::vec2(100.0, 20.0), egui::Sense::hover());
                            ui.painter().rect(
                                rect,
                                5.0,
                                egui::Color32::from_gray(64),
                                egui::Stroke::new(2.0, egui::Color32::WHITE),
                            );

                            if self.render_progress > 0.0 {
                                let underlying_width = rect.width();
                                // Clamp to a minimal width that also looks good visually
                                rect.set_width(
                                    underlying_width * self.render_progress.clamp(0.01,1.0),
                                );
                                ui.painter().rect(
                                    rect,
                                    5.0,
                                    egui::Color32::from_rgb(42, 84, 50),
                                    egui::Stroke::new(2.0, egui::Color32::WHITE),
                                );
                            }

                            // TODO : Create helper function for formating
                            if is_job_running{
                                ui.label(format!("⏳ Progress : {:.2}% \t", self.render_progress * 100.0));
                            }else{
                                let elapsed_time = active.last_render_time().as_secs();
                                let seconds = elapsed_time % 60;
                                let minutes = (elapsed_time / 60) % 60;
                                let hours = (elapsed_time / 60) / 60;
                                if elapsed_time > 3600 {
                                    ui.label(format!("✅ Rendered in {}h {}m {}s",hours,minutes,seconds));
                                } else if elapsed_time > 60{
                                    ui.label(format!("✅ Rendered in {}m {}s", minutes,seconds));
                                }else {
                                    ui.label(format!("✅ Rendered in {}s",  seconds));
                                }
                            }
                        }
                    });
                });

                ui.separator();

                egui::CollapsingHeader::new("Scene Configuration")
                    .default_open(true)
                    .show(ui, |ui| {
                        ui.vertical_centered_justified(|ui| {
                            ui.set_enabled(self.active_render_job.is_some());
                            if ui.button(" ✏ Scene Editor ").clicked() {
                                self.scene_editor.set_visible(!self.scene_editor.visible());
                            }
                        });

                        ui.separator();

                        ui.vertical(|ui| {
                            ui.set_enabled(!is_job_running && self.active_render_job.is_some());
                            ui.label("Scene filename")
                                .on_hover_text("Rename the scene filename (internally only)");
                            let mut scene_filename =
                                if let Some(active) = self.active_render_job.as_mut() {
                                    String::from(
                                        active
                                            .scene_filename()
                                            .file_name()
                                            .unwrap()
                                            .to_str()
                                            .unwrap(),
                                    )
                                } else {
                                    String::from("no scene loaded")
                                };

                            if ui.text_edit_singleline(&mut scene_filename).changed() {
                                if let Some(active) = self.active_render_job.as_mut() {
                                    if !scene_filename.is_empty() {
                                        active.set_scene_filename(
                                            active
                                                .scene_filename()
                                                .parent()
                                                .unwrap()
                                                .join(scene_filename),
                                        );
                                    }
                                }
                            }

                            ui.label("Output filename").on_hover_text(
                                "Supported formats are : exr/hdr or tiff/png/jpg/gif",
                            );
                            let mut output_filename =
                                if let Some(active) = self.active_render_job.as_mut() {
                                    active.output_filename().display().to_string()
                                } else {
                                    String::from("no scene loaded")
                                };

                            ui.text_edit_singleline(&mut output_filename);
                            if let Some(Some(job)) = self
                                .active_render_job
                                .as_mut()
                                .map(|active| active.try_job_mut())
                            {
                                job.set_output_filename(output_filename);
                            }
                        });

                        ui.separator();
                        ui.checkbox(&mut self.display_block_progress, "Display Block Progress");
                    });

                ui.separator();

                ui.vertical_centered_justified(|ui| {
                    if ui.button("❌ Quit").clicked() {
                        self.event_loop_proxy.lock().send_event(TnkiEvent::Exit).ok();
                    }
                });
            });
    }

    fn update_central_view(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut displayed_aov_channel = self.displayed_aov_channel;
            let film_opt = self.active_render_job.as_ref().map(|a| a.film());

            ui.horizontal(|ui| {
                ui.label("Displayed AOV");

                let mut selected_text = "Rendered Image";
                if let Some(film) = film_opt {
                    if let Some(aovs) = film.aovs() {
                        if let Some(aov) = aovs.get(displayed_aov_channel as usize) {
                            selected_text = aov.name();
                        } else {
                            displayed_aov_channel = -1;
                        }
                    } else {
                        displayed_aov_channel = -1;
                    }
                }

                egui::ComboBox::from_id_source("select_displayed_aov")
                    .selected_text(selected_text)
                    .show_ui(ui, |ui| {
                        if let Some(film) = film_opt {
                            ui.selectable_value(&mut displayed_aov_channel, -1, "Rendered Image");
                            if let Some(aovs) = film.aovs() {
                                for (i, aov) in aovs.iter().enumerate() {
                                    ui.selectable_value(
                                        &mut displayed_aov_channel,
                                        i as i32,
                                        aov.name(),
                                    );
                                }
                            }
                        }
                    });

                ui.scope(|ui| {
                    let mut active = self.flycam.active();

                    ui.set_enabled(self.scene_editor.preview_mode());

                    if ui
                        .checkbox(&mut active, "🎥 FlyCam")
                        .on_disabled_hover_text(
                            "Enables camera control when Preview Mode is activated",
                        )
                        .clicked()
                    {
                        self.flycam.set_active(active);
                    }
                    if self.flycam.active() {
                        self.flycam.update_ui(ui);
                    }
                });
            });

            if self.displayed_aov_channel != displayed_aov_channel {
                self.displayed_aov_channel = displayed_aov_channel;
                if let Some(active_render_job) = self.active_render_job.as_ref() {
                    let (render_job, _) = active_render_job.spawn_render_job();
                    self.queue_texture_update(render_job, false);
                }
            }

            egui::Frame::dark_canvas(ui.style()).show(ui, |ui| {
                let (rect, response) = ui.allocate_exact_size(
                    egui::Vec2::new(ui.available_width(), ui.available_height()),
                    egui::Sense::drag(),
                );

                if self.flycam.active() && self.scene_editor.preview_mode() {
                    let sensor_opt = self
                        .active_render_job
                        .as_mut()
                        .map(|a| &mut a.scene_config_mut().sensor);
                    if let Some(sensor) = sensor_opt {
                        self.flycam.update_camera(
                            response,
                            ui.ctx(),
                            sensor,
                            &mut self.scene_editor.scene_edits_mut(),
                        );
                    }
                }

                let render_frame = self.render_frame.clone();
                let film_aspect_ratio = self.active_film().map(|film| film.aspect_ratio);

                let aov_data_format = self.active_film().map_or(DataFormat::Xyz, |film| {
                    film.aovs().map_or(DataFormat::Xyz, |aovs| {
                        if let Some(aov) = aovs.get(displayed_aov_channel as usize) {
                            aov.data_format()
                        } else {
                            DataFormat::Xyz
                        }
                    })
                });

                let callback = egui::PaintCallback {
                    rect,
                    callback: Arc::new(egui_glow::CallbackFn::new(move |_info, painter| {
                        render_frame.lock().draw(
                            painter.gl(),
                            rect.aspect_ratio(),
                            film_aspect_ratio,
                            aov_data_format,
                        );
                    })),
                };
                ui.painter().add(callback);
            });
        });
    }

    fn update_render_progress(&mut self) -> bool {
        let mut progress_made = false;
        if let Some(receiver) = self
            .active_render_job
            .as_ref()
            .map(|active| active.progress_receiver())
        {
            for progress_data in receiver.try_iter() {
                match progress_data {
                    ProgressReport::StartBlock((block_bounds, thread_id)) => {
                        if let Some(film) = self.active_film() {
                            if self.display_block_progress {
                                let extent = block_bounds.extent();
                                let quad_scale = [
                                    extent.x as f32 / film.resolution.x as f32,
                                    extent.y as f32 / film.resolution.y as f32,
                                ];
                                let quad_translate = [
                                    (block_bounds.min.x as f32 / film.resolution.x as f32),
                                    1.0 - (block_bounds.max.y as f32 / film.resolution.y as f32), // Making sure we are in the right space for Opengl
                                ];

                                self.render_frame
                                    .lock()
                                    .progress_quads_transforms
                                    .insert(thread_id, (quad_scale, quad_translate));
                            }
                        }
                    }
                    ProgressReport::EndBlock((percent_progress, thread_id)) => {
                        self.render_frame
                            .lock()
                            .progress_quads_transforms
                            .remove(&thread_id);
                        self.render_progress += percent_progress;
                    }
                    ProgressReport::RenderEnd => {
                        self.render_progress = 1.0;
                    }
                }
                progress_made = true;
            }
        }
        progress_made
    }

    fn lazy_render_frame_update(&mut self) {
        // Check if enough time passed to update the render texture again
        if (self.preview_mode() || self.active_render_job_running())
            && self.render_frame.lock().update_render_texture
            && self
                .render_frame
                .lock()
                .render_texture_last_update
                .elapsed()
                > Duration::from_millis(34)
        {
            if let Some(active_render_job) = self.active_render_job.as_ref() {
                if active_render_job.film().updated() {
                    // TODO : better optimised using Arc<Film> ?
                    let (render_job, _) = active_render_job.spawn_render_job();
                    self.queue_texture_update(render_job, true);
                }
            }
        }
    }

    pub fn queue_texture_update(&self, render_job: Arc<RenderJob>, lazy_update: bool) {
        let event_loop_proxy = self.event_loop_proxy.clone();
        let displayed_aov_channel = self.displayed_aov_channel;
        self.executor.spawn_ok(async move {
            if lazy_update {
                if let Some(data) = render_job.film().copy_data_lazy(displayed_aov_channel) {
                    event_loop_proxy
                        .lock()
                        .send_event(TnkiEvent::TextureUpdate(data))
                        .ok();
                }
            } else {
                event_loop_proxy
                    .lock()
                    .send_event(TnkiEvent::TextureUpdate(
                        render_job.film().copy_data(displayed_aov_channel),
                    ))
                    .ok();
            }
        });
        self.render_frame.lock().update_render_texture = false;
    }

    pub fn render_job_end(&mut self, write_bitmap: bool) {
        if let Some(active_render_job) = self.active_render_job.as_ref() {
            let (render_job, _) = active_render_job.spawn_render_job();
            self.queue_texture_update(render_job, false);
            if write_bitmap {
                active_render_job.write_bitmap();
            }
            self.render_frame.lock().progress_quads_transforms.clear();
        }
        self.active_render_job
            .as_mut()
            .map(|job| job.set_running(false));
    }

    pub fn update_render_frame_texture(&mut self, texture_data: Vec<f32>) {
        let film_res_opt = self.active_film().map(|film| film.resolution);

        if let Some(film_res) = film_res_opt {
            if texture_data.len() == (film_res.x * film_res.y * 4) as usize {
                self.render_frame
                    .lock()
                    .update_render_texture(&self.gl, texture_data, film_res);
            } else if !self.preview_mode() {
                // We only panic if not in preview mode, udpdates
                // can be slower than the change in resolution in that case
                panic!("Texture data size mismatch");
            }
        }
    }

    /// Returns the active scene's parent folder or the current working directory
    fn default_file_dialog_location(&self) -> PathBuf {
        self.active_render_job
            .as_ref()
            .map_or(std::env::current_dir().unwrap(), |active| {
                active.scene_filename().parent().unwrap().to_path_buf()
            })
    }

    /// Open a scene file asynchronously from the disk
    fn open_scene(&self) {
        let file_dialog = rfd::AsyncFileDialog::new()
            .set_directory(&self.default_file_dialog_location())
            .add_filter("taranaki scene file", &["tnki"])
            .pick_file();
        let event_loop_proxy = self.event_loop_proxy.clone();
        self.executor.spawn_ok(async move {
            if let Some(file_handle) = file_dialog.await {
                let filename = file_handle.path().to_path_buf();
                let mut output_filename = filename.clone();
                output_filename.set_extension("exr");

                event_loop_proxy
                    .lock()
                    .send_event(TnkiEvent::AddRenderJob(Box::new(RenderJob::new(
                        filename,
                        output_filename,
                        false,
                    ))))
                    .ok();
            }
        });
    }

    /// Saves the current film as a bitmap on disk asynchronously
    fn save_bitmap(&self) {
        let file_dialog = rfd::AsyncFileDialog::new()
            .set_directory(&self.default_file_dialog_location())
            .add_filter("hdr image", &["exr", "hdr"])
            .add_filter("ldr image", &["png", "tiff", "jpg", "gif"])
            .save_file();
        let event_loop_proxy = self.event_loop_proxy.clone();
        self.executor.spawn_ok(async move {
            if let Some(file_handle) = file_dialog.await {
                let filename = file_handle.path().to_path_buf();
                event_loop_proxy
                    .lock()
                    .send_event(TnkiEvent::SaveBitmapAs(filename))
                    .ok();
            }
        });
    }

    /// Saves the current scene as a Tnki file on disk asynchronously
    fn save_scene(&self) {
        let file_dialog = rfd::AsyncFileDialog::new()
            .set_directory(&self.default_file_dialog_location())
            .add_filter("taranaki scene file", &["tnki"])
            .save_file();
        let event_loop_proxy = self.event_loop_proxy.clone();
        self.executor.spawn_ok(async move {
            if let Some(file_handle) = file_dialog.await {
                let filename = file_handle.path().to_path_buf();
                event_loop_proxy
                    .lock()
                    .send_event(TnkiEvent::SaveSceneAs(filename))
                    .ok();
            }
        });
    }

    /// Returns wether we are running in preview mode
    pub fn preview_mode(&self) -> bool {
        self.scene_editor.preview_mode()
    }

    /// Returns a reference to current render job's film if any
    pub fn active_film(&self) -> Option<&Film> {
        self.active_render_job.as_ref().map(|job| job.film())
    }

    /// Returns a reference to the active render job
    pub fn active_render_job(&self) -> Option<&ActiveRenderJob> {
        self.active_render_job.as_ref()
    }

    /// Returns a reference to the active render job
    pub fn active_render_job_mut(&mut self) -> Option<&mut ActiveRenderJob> {
        self.active_render_job.as_mut()
    }

    pub fn active_render_job_running(&self) -> bool {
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

        self.active_render_job = Some(new_active_render_job);
        self.render_frame.lock().clear(&self.gl);
    }

    pub fn remove_active_render_job(&mut self) {
        let queued_render_job = self.queued_render_jobs.pop();

        // Simply take the active job to remove it
        self.active_render_job.take();
        self.render_frame.lock().clear(&self.gl);
        self.render_progress = 0.0;

        // And replace it with the next render job from the queue if available
        if let Some(render_job) = queued_render_job {
            let new_active_render_job = ActiveRenderJob::new(render_job);
            self.active_render_job = Some(new_active_render_job);
        }
    }

    pub fn add_render_job_as_active(&mut self, render_job: RenderJob) {
        let new_active_render_job = ActiveRenderJob::new(render_job);

        if let Some(active) = self.active_render_job.take() {
            self.queued_render_jobs.push(active.unwrap_render_job());
        }

        self.active_render_job = Some(new_active_render_job);
        self.render_frame.lock().clear(&self.gl);
        self.render_progress = 0.0;
    }

    pub fn add_render_job(&mut self, render_job: RenderJob) {
        self.queued_render_jobs.push(render_job);
    }

    pub fn destroy_render_frame(&mut self) {
        self.render_frame.lock().destroy(&self.gl);
    }
}
