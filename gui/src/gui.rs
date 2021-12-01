use futures::executor::ThreadPool;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use taranaki_core::base::logger::{error, info};
use taranaki_core::base::vector::Vector2f32;
use taranaki_core::renderjob::{ProgressReport, RenderError, RenderSuccess};
use taranaki_core::scene::SceneConfig;

use glium::glutin::event_loop::EventLoopProxy;
use glium::{self};

use taranaki_core::{
    base::logger::warn,
    film::Film,
    renderjob::{ActiveRenderJob, RenderJob},
};

use crate::tnkieventhandler::TnkiEvent;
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
    scene_editor: SceneEditor,
    render_frame: RenderFrame,
    render_progress: f32,
    display_block_progress: bool,
}

impl Gui {
    pub fn new(
        mut queued_render_jobs: Vec<RenderJob>,
        display: glium::Display,
        event_loop_proxy: EventLoopProxy<TnkiEvent>,
        executor: ThreadPool,
    ) -> Self {
        let scene_editor = SceneEditor::new(event_loop_proxy.clone());
        let active_render_job = queued_render_jobs
            .pop()
            .map(|job| ActiveRenderJob::new(job));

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
            scene_editor,
            render_frame,
            render_progress: 0.0,
            display_block_progress: true,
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

        self.update_render_panel();

        self.lazy_render_frame_update();

        self.update_render_progress();

        self.active_render_job = self.scene_editor.update(
            &self.egui.ctx().clone(),
            self.active_render_job.take(),
            &mut self.render_frame,
            &self.executor,
            &mut self.render_progress,
        );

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
                    ui.add_space(1.0);
                    if ui.button(" 🗋 New Empty Scene ").clicked() {
                        self.event_loop_proxy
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
                    ui.add_space(-3.0);
                    ui.separator();
                    ui.add_space(-3.0);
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
                egui::menu::menu(ui, "Tools", |ui| {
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
            // Add a one pixel padding for esthetics
            self.render_frame.render_texture_padding.min.y =
                ui.min_rect().min.y + ui.min_rect().max.y + 1.0;
        });
    }

    fn update_render_panel(&mut self) {
        let mut is_job_running = self.active_render_job_running();

        let left_pannel_rect = egui::SidePanel::left("Render Panel")
            .max_width(LEFT_PANEL_DEFAULT_WIDTH)
            .resizable(false)
            .show(&self.egui.ctx().clone(), |ui| {
                ui.add_space(2.0);

                ui.horizontal(|ui| {
                    ui.set_enabled(!is_job_running);
                    ui.label("Select a scene ");
                    egui::ComboBox::from_id_source("Scene Selector")
                        .width(ui.available_width())
                        .selected_text(self.active_render_job.as_ref().map_or("None", |active| {
                            &active.scene_filename().file_name().unwrap().to_str().unwrap()
                        }))
                        .show_ui(ui, |ui| {
                            let mut selected_value = 0;
                            if let Some(active) = self.active_render_job.as_ref()
                            {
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
                                .on_hover_text(active.scene_filename().display());
                            }
                            for (job_idx, job) in self.queued_render_jobs.iter().enumerate() {
                                if let Some(config) = job.scene_config(){
                                    ui.selectable_value(
                                        &mut selected_value,
                                        job_idx + 1,
                                        config.filename.file_name().unwrap().to_str().unwrap(),
                                    )
                                    .on_hover_text(config.filename.display());
                                }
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
                    if ui.button("⟳").on_hover_text("Reload the active scene from disk").clicked(){
                        if let Some(active) =  self.active_render_job.take(){
                            self.event_loop_proxy.send_event(TnkiEvent::AddRenderJob(Box::new(RenderJob::new(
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
                                        self.render_frame.reset_to_black(&self.display);
                                        self.render_progress = 0.0;
                                        active.set_running(true);
                                        let (render_job,sender) = active.spawn_render_job();
                                        let event_loop_proxy = self.event_loop_proxy.clone(); 
                                        self.executor.spawn_ok(async move {
                                            info!("Rendering... "); 
                                            match render_job.render( sender) {
                                                Ok(RenderSuccess) => {
                                                    event_loop_proxy
                                                        .send_event(TnkiEvent::RenderJobEnd(true))
                                                        .ok();
                                                }
                                                Err(RenderError::Interrupted) => {
                                                    warn!("The render was interrupted");
                                                    event_loop_proxy
                                                        .send_event(TnkiEvent::RenderJobEnd(true))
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
                                    self.render_frame.update_render_texture = true;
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
                        ui.vertical_centered_justified(|ui|{
                            ui.set_enabled(self.active_render_job.is_some());
                            if ui.button(" ✏ Scene Editor ").clicked() {
                                self.scene_editor.set_visible(!self.scene_editor.visible());
                            }
                        });

                        ui.separator();

                        // Soon with : https://github.com/emilk/egui/pull/531
                        ui.vertical(|ui|{

                            ui.set_enabled(!is_job_running && self.active_render_job.is_some());
                            ui.label("Scene filename").on_hover_text("Rename the scene filename (internally only)");
                            let mut scene_filename = if let Some(active) = self.active_render_job.as_mut(){
                                String::from(active.scene_filename().file_name().unwrap().to_str().unwrap())
                            } else{
                                String::from("no scene loaded")
                            };

                            if ui.text_edit_singleline(&mut scene_filename).changed(){
                                if let Some(active) = self.active_render_job.as_mut(){
                                    if !scene_filename.is_empty(){
                                        active.set_scene_filename(active.scene_filename().parent().unwrap().join(scene_filename));
                                    }
                                }
                            }

                            ui.label("Output filename").on_hover_text("Supported formats are : exr/hdr or tiff/png/jpg/gif");
                            let mut output_filename = if let Some(active) = self.active_render_job.as_mut(){
                                active.output_filename().display().to_string()
                            } else{
                                String::from("no scene loaded")
                            };

                            ui.text_edit_singleline(&mut output_filename);
                            if let Some(Some(job)) = self.active_render_job.as_mut().map(|active|active.try_job_mut()){
                                job.set_output_filename(output_filename);
                            }
                        });

                        ui.separator();
                        ui.checkbox(&mut self.display_block_progress, "Display Block Progress");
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

    fn update_render_progress(&mut self) {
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
                                let quad_scale = Vector2f32::new(
                                    extent.x as f32 / film.resolution.x as f32,
                                    extent.y as f32 / film.resolution.y as f32,
                                );
                                let quad_translate = Vector2f32::new(
                                    -1.0 + (quad_scale.x * 0.5
                                        + block_bounds.min.x as f32 / film.resolution.x as f32)
                                        * 2.0,
                                    -1.0 + (quad_scale.y * 0.5
                                        + block_bounds.min.y as f32 / film.resolution.y as f32)
                                        * 2.0,
                                );
                                #[rustfmt::skip]
                                let block_transform = [
                                    [quad_scale.x, 0.0, 0.0, 0.0],
                                    [0.0, quad_scale.y, 0.0, 0.0],
                                    [0.0, 0.0, 1.0, 0.0],
                                    [quad_translate.x, -quad_translate.y, 0.0, 1.0],
                                ];
                                self.render_frame
                                    .progress_quads_transforms
                                    .insert(thread_id, block_transform);
                            }
                        }
                    }
                    ProgressReport::EndBlock((percent_progress, thread_id)) => {
                        self.render_frame
                            .progress_quads_transforms
                            .remove(&thread_id);
                        self.render_progress += percent_progress;
                    }
                    ProgressReport::RenderEnd => {
                        self.render_progress = 1.0;
                    }
                }
            }
        }
    }

    fn lazy_render_frame_update(&mut self) {
        // Check if enough time passed to update the render texture again
        if (self.preview_mode() || self.active_render_job_running())
            && self.render_frame.update_render_texture
            && self.render_frame.render_texture_update_time.elapsed() > Duration::from_millis(34)
        {
            if let Some(active_render_job) = self.active_render_job.as_ref() {
                // Avoid any extra copy of the framebuffer if we have not received the previous udpate yet
                if active_render_job.film().updated() {
                    self.render_frame.update_render_texture = false;
                    // TODO : better optimised using Arc<Film> ? 
                    let (render_job,_) = active_render_job.spawn_render_job();
                    let event_loop_proxy = self.event_loop_proxy.clone();
                    self.executor.spawn_ok(async move {
                        if let Some(data) = render_job.film().pixel_data_lazy() {
                            event_loop_proxy
                                .send_event(TnkiEvent::TextureUpdate(data))
                                .ok();
                        }
                    });
                }
            }
        }
    }

    pub fn render_job_end(&mut self, write_bitmap: bool) {
        if let Some(active_render_job) = self.active_render_job.as_mut() {
            // let event_loop_proxy = self.event_loop_proxy.clone();
            let (render_job,_) = active_render_job.spawn_render_job();
            let event_loop_proxy = self.event_loop_proxy.clone();
            // Do a last (blocking) read of the film without try_lock
            self.executor.spawn_ok(async move {
                event_loop_proxy
                    .send_event(TnkiEvent::TextureUpdate(render_job.film().pixel_data()))
                    .ok();
            });
            active_render_job.set_running(false);
            if write_bitmap {
                active_render_job.write_bitmap();
            }
            self.render_frame.progress_quads_transforms.clear();
        }
    }

    pub fn update_render_frame_texture(&mut self, texture_data: Vec<f32>) {
        if let Some(film) = self.active_film() {
            if texture_data.len() == (film.resolution.x * film.resolution.y * 4) as usize {
                self.render_frame.render_texture = glium::texture::Texture2d::with_format(
                    &self.display,
                    glium::texture::RawImage2d::from_raw_rgba(
                        texture_data,
                        (film.resolution.x as u32, film.resolution.y as u32),
                    ),
                    glium::texture::UncompressedFloatFormat::F32F32F32F32,
                    glium::texture::MipmapsOption::NoMipmap,
                )
                .unwrap();
                self.render_frame.update_render_texture = true;
                self.render_frame.render_texture_update_time = Instant::now();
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

    // Both native_dialog and rdf are multi-plateform however both have some downsides.
    // On linux system rfd uses gtk which is a huge dependency, native-dialog does not rely on gtk
    // Unfortunately, macos file-dialogs have to be asyncronous due to an issue in winit and only
    // rfd offers async file dialog
    #[cfg(target_os = "linux")]
    fn open_scene(&self) {
        let file_dialog = native_dialog::FileDialog::new()
            .set_location(&self.default_file_dialog_location())
            .add_filter("taranaki scene file", &["tnki"])
            .show_open_single_file();
        let event_loop_proxy = self.event_loop_proxy.clone();
        self.executor.spawn_ok(async move {
            if let Ok(Some(filename)) = file_dialog {
                let mut output_filename = filename.clone();
                output_filename.set_extension("exr");

                event_loop_proxy
                    .send_event(TnkiEvent::AddRenderJob(Box::new(RenderJob::new(
                        filename,
                        output_filename,
                        false,
                    ))))
                    .ok();
            }
        });
    }

    #[cfg(not(target_os = "linux"))]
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
                    .send_event(TnkiEvent::AddRenderJob(Box::new(RenderJob::new(
                        filename,
                        output_filename,
                        false,
                    ))))
                    .ok();
            }
        });
    }

    #[cfg(target_os = "linux")]
    fn save_bitmap(&self) {
        let file_dialog = native_dialog::FileDialog::new()
            .set_location(&self.default_file_dialog_location())
            .add_filter("hdr image", &["exr", "hdr"])
            .add_filter("ldr image", &["png", "tiff", "jpg", "gif"])
            .show_save_single_file();
        let event_loop_proxy = self.event_loop_proxy.clone();
        self.executor.spawn_ok(async move {
            if let Ok(Some(filename)) = file_dialog {
                event_loop_proxy
                    .send_event(TnkiEvent::SaveBitmapAs(filename))
                    .ok();
            }
        });
    }

    #[cfg(not(target_os = "linux"))]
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
                    .send_event(TnkiEvent::SaveBitmapAs(filename))
                    .ok();
            }
        });
    }

    #[cfg(target_os = "linux")]
    fn save_scene(&self) {
        let file_dialog = native_dialog::FileDialog::new()
            .set_location(&self.default_file_dialog_location())
            .add_filter("taranaki scene file", &["tnki"])
            .show_save_single_file();
        let event_loop_proxy = self.event_loop_proxy.clone();
        self.executor.spawn_ok(async move {
            if let Ok(Some(filename)) = file_dialog {
                event_loop_proxy
                    .send_event(TnkiEvent::SaveSceneAs(filename))
                    .ok();
            }
        });
    }

    #[cfg(not(target_os = "linux"))]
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
        self.render_frame.reset_to_black(&self.display);
    }

    pub fn remove_active_render_job(&mut self) {
        let queued_render_job = self.queued_render_jobs.pop();

        // Simply take the active job to remove it
        self.active_render_job.take();
        self.render_frame.reset_to_black(&self.display);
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
        self.render_frame.reset_to_black(&self.display);
        self.render_progress = 0.0;
    }

    pub fn add_render_job(&mut self, render_job: RenderJob) {
        self.queued_render_jobs.push(render_job);
    }
}
