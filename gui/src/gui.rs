use egui_glium::EguiGlium;
use futures::executor::ThreadPool;
use std::{
    sync::Arc,
    sync::{atomic::AtomicBool, atomic::Ordering as AtomicOrdering},
    thread::JoinHandle,
};

use glium;
use glium::glutin::event_loop::EventLoopProxy;

use taranaki_core::{
    base::logger::warn,
    base::{configparsing::ConfigUi, vector::Vector2f},
    film::Film,
    renderer::{render, RenderJob, TnkiEvent},
    samplers::SamplerPlugin,
    scene::Scene,
};

// These are SOFT max used to estimate the offset of the framebuffer at start
pub const LEFT_PANEL_MAX_WIDTH: f32 = 300.0;
pub const MENU_BAR_MAX_HEIGHT: f32 = 20.0;

pub struct EditorConfig {
    pub editor_visible: bool,
    pub scene_config_text: String,
}

impl EditorConfig {
    pub fn new() -> EditorConfig {
        EditorConfig {
            editor_visible: false,
            scene_config_text: String::from("Load a scene to edit it"),
        }
    }

    pub fn replace_with(&mut self, scene: &Scene) {
        self.editor_visible = self.editor_visible;
        self.scene_config_text = toml::to_string_pretty(&scene.config).unwrap();
    }
}

pub struct StateConfig {
    pub should_quit: bool,
    render_jobs: Vec<RenderJob>,
    current_render_job_idx: usize,
    active_render_job: Option<(Arc<RenderJob>, JoinHandle<()>)>,
    pub last_film: Option<Film>,
    pub progress_num_blocks_samples: Option<usize>,
    pub editor_config: EditorConfig,
}

impl StateConfig {
    pub fn new(render_jobs: Vec<RenderJob>) -> Self {
        let mut editor_config = EditorConfig::new();
        if let Some(render_job) = render_jobs.first() {
            editor_config.replace_with(&render_job.scene)
        }
        StateConfig {
            should_quit: false,
            render_jobs,
            current_render_job_idx: 0,
            active_render_job: None,
            last_film: None,
            progress_num_blocks_samples: None,
            editor_config,
        }
    }

    /// Returns a reference to current render job's film if any or the last completed one
    pub fn active_film(&self) -> Option<&Film> {
        if let Some((active_job, _)) = self.active_render_job.as_ref() {
            Some(active_job.film())
        } else if let Some(film) = &self.last_film {
            Some(film)
        } else {
            None
        }
    }

    /// Returns a reference to the render jobs
    pub fn render_jobs(&self) -> &[RenderJob] {
        &self.render_jobs
    }

    pub fn active_or_current_render_job(&self) -> Option<&RenderJob> {
        if let Some((active_job, _)) = self.active_render_job.as_ref() {
            Some(active_job)
        } else {
            self.render_jobs.get(self.current_render_job_idx)
        }
    }

    pub fn take_active_render_job(&mut self) -> Option<(Arc<RenderJob>, JoinHandle<()>)> {
        self.active_render_job.take()
    }

    /// Returns a reference to current render job's film if any or the last completed one
    pub fn active_render_job(&self) -> Option<&Arc<RenderJob>> {
        self.active_render_job
            .as_ref()
            .map(|(active_job, _)| active_job)
    }

    pub fn current_render_job(&self) -> Option<&RenderJob> {
        self.render_jobs.get(self.current_render_job_idx)
    }

    pub fn set_current_render_job(&mut self, render_job_idx: usize) {
        if self.current_render_job_idx != render_job_idx {
            self.editor_config
                .replace_with(&self.render_jobs[self.current_render_job_idx].scene);
            self.current_render_job_idx = render_job_idx;
        }
    }

    pub fn add_render_job_as_current(&mut self, render_job: RenderJob) {
        self.editor_config.replace_with(&render_job.scene);
        self.current_render_job_idx = self.render_jobs.len();
        self.render_jobs.push(render_job);
    }

    pub fn add_render_job(&mut self, render_job: RenderJob) {
        self.render_jobs.push(render_job);
    }
}

pub struct Gui;

impl Gui {
    pub fn update(
        display: &glium::Display,
        egui: &mut EguiGlium,
        state_config: &mut StateConfig,
        render_texture_padding: &mut Vector2f,
        update_render_texture: &mut bool,
        render_should_stop: Arc<AtomicBool>,
        progress: &mut usize,
        event_loop_proxy: EventLoopProxy<TnkiEvent>,
        executor: &ThreadPool,
    ) -> (bool, Vec<egui::epaint::ClippedShape>) {
        egui.begin_frame(&display);

        let editor_text = &mut state_config.editor_config.scene_config_text;
        let editor_visible = &mut state_config.editor_config.editor_visible;
        let editable_scene_config = state_config
            .render_jobs
            .get_mut(state_config.current_render_job_idx);

        egui::Window::new("Scene Editor")
            .open(editor_visible)
            .resizable(true)
            .scroll(true)
            .show(egui.ctx(), |ui| {
                ui.set_min_height(400.0);
                ui.vertical_centered_justified(|ui| {
                    egui::CollapsingHeader::new("Scene Configuration File").show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(editor_text)
                                .code_editor()
                                .lock_focus(true),
                        );
                    });
                    if let Some(job) = editable_scene_config {
                        job.scene.config.configurable_ui(ui, egui.ctx());
                        if ui.button("Brute-Force Rebuild!").clicked() {
                            job.scene.rebuild();
                        }
                    }
                });
            });

        egui::TopPanel::top("Menu and info").show(egui.ctx(), |ui| {
            ui.set_max_height(MENU_BAR_MAX_HEIGHT);
            egui::menu::bar(ui, |ui| {
                ui.style_mut().spacing.item_spacing = egui::vec2(8.0, 3.0);
                egui::menu::menu(ui, "File", |ui| {
                    ui.add_space(4.0);

                    if ui.button(" 🗁 Open Scene ").clicked() {
                        let event_loop_proxy = event_loop_proxy.clone();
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
                        state_config.editor_config.editor_visible = true;
                    }
                    ui.add_space(2.0);
                });
                if let Some(render_job) = state_config.active_or_current_render_job() {
                    ui.centered_and_justified(|ui| {
                        ui.label(format!(
                            "Loaded Scene : {}",
                            render_job.scene_filename.display()
                        ));
                    });
                }
            });
            // Add a one pixel padding for esthetics
            render_texture_padding.y = ui.min_rect().min.y + ui.min_rect().max.y + 1.0;
        });

        egui::SidePanel::left("Render Panel", LEFT_PANEL_MAX_WIDTH).show(egui.ctx(), |ui| {
            ui.add_space(2.0);

            ui.horizontal(|ui| {
                ui.set_enabled(state_config.active_render_job.is_none());
                ui.label("Select a scene :");
                egui::ComboBox::from_id_source("Scene Selector")
                    .width(ui.available_width())
                    .selected_text(
                        state_config
                            .active_or_current_render_job()
                            .map_or("None", |job| {
                                &job.scene_filename.file_name().unwrap().to_str().unwrap()
                            }),
                    )
                    .show_ui(ui, |ui| {
                        let mut selected_value = state_config.current_render_job_idx;
                        for (job_idx, job) in state_config.render_jobs.iter().enumerate() {
                            ui.selectable_value(
                                &mut selected_value,
                                job_idx,
                                job.scene_filename.file_name().unwrap().to_str().unwrap(),
                            )
                            .on_hover_text(job.scene_filename.display());
                        }
                        state_config.set_current_render_job(selected_value);
                    });
            });

            ui.group(|ui| {
                ui.vertical_centered(|ui| {
                    ui.heading("Scene Render");

                    ui.vertical_centered_justified(|ui| {
                        ui.vertical_centered_justified(|ui| {
                            ui.set_enabled(state_config.active_render_job.is_none());
                            if ui.button("▶ Start").clicked() {
                                if state_config.active_render_job.is_none()
                                    && !state_config.render_jobs.is_empty()
                                {
                                    // Make sure we reset the stop flag
                                    render_should_stop.store(false, AtomicOrdering::Relaxed);

                                    let active_render_job = Arc::new(
                                        state_config
                                            .render_jobs
                                            .remove(state_config.current_render_job_idx),
                                    );
                                    // We only update this when we start a render to keep the last progress on screen
                                    state_config.progress_num_blocks_samples =
                                        Some(active_render_job.num_blocks_samples());
                                    // Clone the needed references
                                    let render_should_stop = render_should_stop.clone();
                                    let event_loop_proxy = event_loop_proxy.clone();
                                    let render_job = active_render_job.clone();
                                    let render_job_handle = std::thread::spawn(move || {
                                        render(
                                            render_job,
                                            render_should_stop,
                                            None,
                                            Some(event_loop_proxy),
                                        );
                                    });
                                    state_config.active_render_job =
                                        Some((active_render_job, render_job_handle));
                                    *update_render_texture = true;
                                    *progress = 0;
                                }
                            }
                        });
                        ui.vertical_centered_justified(|ui| {
                            ui.set_enabled(state_config.active_render_job.is_some());
                            if ui.button("⏹ Stop").clicked() {
                                if state_config.active_render_job.is_some() {
                                    event_loop_proxy.send_event(TnkiEvent::EndRenderJob).ok();
                                }
                            }
                        });
                    });
                });

                ui.vertical_centered_justified(|ui| {
                    if let Some(num_blocks_samples) = state_config.progress_num_blocks_samples {
                        let percentage = 100.0 * *progress as f32 / num_blocks_samples as f32;

                        let (mut rect, _response) =
                            ui.allocate_at_least(egui::vec2(100.0, 20.0), egui::Sense::hover());
                        ui.painter().rect(
                            rect,
                            5.0,
                            egui::Color32::from_gray(64),
                            egui::Stroke::new(2.0, egui::Color32::WHITE),
                        );

                        if *progress <= num_blocks_samples && percentage > 3.0 {
                            let underlying_width = rect.width();
                            rect.set_width(
                                underlying_width * *progress as f32 / num_blocks_samples as f32,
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

            egui::CollapsingHeader::new("Render Configuration")
                .default_open(true)
                .show(ui, |ui| {
                    if let Some(render_job) = state_config
                        .render_jobs
                        .get_mut(state_config.current_render_job_idx)
                    {
                        ui.set_enabled(true);
                        let mut samples_per_progression =
                            render_job.scene.sampler.samples_per_progression();
                        let sample_count = render_job.scene.sampler.sample_count();

                        ui.horizontal(|ui| {
                            ui.label("Samples per progression: ").on_hover_text(
                                "Changes the number of samples per pixel used per iteration.",
                            );
                            ui.add(
                                egui::DragValue::new(&mut samples_per_progression)
                                    .speed(0.5)
                                    .clamp_range(1..=sample_count),
                            );
                            render_job.set_samples_per_progression(samples_per_progression);
                        });
                    } else if let Some((active_job, _)) = &state_config.active_render_job {
                        ui.set_enabled(false);
                        let mut samples_per_progression =
                            active_job.scene.sampler.samples_per_progression();
                        ui.horizontal(|ui| {
                            ui.label("Samples per progression: ");
                            ui.add(egui::DragValue::new(&mut samples_per_progression).speed(0.5));
                        });
                    } else {
                        ui.set_enabled(false);
                    }
                });

            ui.separator();

            if ui.button("Replace with Diffuse").clicked() {
                if let Some(render_job) = state_config
                    .render_jobs
                    .get_mut(state_config.current_render_job_idx)
                {
                    render_job.set_testing(2.0).unwrap();
                }
            }

            ui.separator();

            ui.vertical_centered_justified(|ui| {
                if ui.button("❌ Quit").clicked() {
                    render_should_stop.store(true, AtomicOrdering::Relaxed);
                    state_config
                        .active_render_job
                        .take()
                        .map(|(_, handle)| handle.join());
                    state_config.should_quit = true;
                }
            });
            render_texture_padding.x = ui.min_rect().min.x + ui.min_rect().max.x + 1.0;
        });

        egui.end_frame(&display)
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
}
