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
    base::vector::Vector2f,
    film::Film,
    renderer::{render, RenderJob, TnkiEvent},
    samplers::SamplerPlugin,
};

// These are SOFT max used to estimate the offset of the framebuffer at start
pub const LEFT_PANEL_MAX_WIDTH: f32 = 300.0;
pub const MENU_BAR_MAX_HEIGHT: f32 = 20.0;

pub struct StateConfig {
    pub should_quit: bool,
    pub render_jobs: Vec<RenderJob>,
    pub current_render_job_idx: usize,
    pub active_render_job: Option<(Arc<RenderJob>, JoinHandle<()>)>,
    pub last_film: Option<Film>,
    pub progress_num_blocks_samples: Option<usize>,
}

impl StateConfig {
    pub fn new(render_jobs: Vec<RenderJob>) -> Self {
        StateConfig {
            should_quit: false,
            render_jobs: render_jobs,
            current_render_job_idx: 0,
            active_render_job: None,
            last_film: None,
            progress_num_blocks_samples: None,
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
}

pub struct Gui;

impl Gui {
    pub fn update(
        display: &glium::Display,
        egui: &mut EguiGlium,
        gui_config: &mut StateConfig,
        render_texture_padding: &mut Vector2f,
        update_render_texture: &mut bool,
        render_should_stop: Arc<AtomicBool>,
        progress: &mut usize,
        event_loop_proxy: EventLoopProxy<TnkiEvent>,
        executor: &ThreadPool,
    ) -> (bool, Vec<egui::epaint::ClippedShape>) {
        egui.begin_frame(&display);

        egui::TopPanel::top("Menu and info").show(egui.ctx(), |ui| {
            ui.set_max_height(MENU_BAR_MAX_HEIGHT);
            egui::menu::bar(ui, |ui| {
                egui::menu::menu(ui, "File", |ui| {
                    ui.add_space(4.0);
                    ui.style_mut().spacing.item_spacing = egui::vec2(8.0, 3.0);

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
                if let Some(render_job) = gui_config
                    .render_jobs
                    .get(gui_config.current_render_job_idx)
                {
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
                ui.set_enabled(gui_config.active_render_job.is_none());
                ui.label("Select a scene :");
                egui::ComboBox::from_id_source(0)
                    .width(ui.available_width())
                    .selected_text(
                        gui_config.active_render_job.as_ref().map_or(
                            gui_config
                                .render_jobs
                                .get(gui_config.current_render_job_idx)
                                .map_or("None", |job| {
                                    &job.scene_filename.file_name().unwrap().to_str().unwrap()
                                }),
                            |(job, _)| job.scene_filename.file_name().unwrap().to_str().unwrap(),
                        ),
                    )
                    .show_ui(ui, |ui| {
                        for (job_idx, job) in gui_config.render_jobs.iter().enumerate() {
                            ui.selectable_value(
                                &mut gui_config.current_render_job_idx,
                                job_idx,
                                job.scene_filename.file_name().unwrap().to_str().unwrap(),
                            )
                            .on_hover_text(job.scene_filename.display());
                        }
                    });
            });

            ui.group(|ui| {
                ui.vertical_centered(|ui| {
                    ui.heading("Scene Render");

                    ui.vertical_centered_justified(|ui| {
                        ui.vertical_centered_justified(|ui| {
                            ui.set_enabled(gui_config.active_render_job.is_none());
                            if ui.button("▶ Start").clicked() {
                                if gui_config.active_render_job.is_none()
                                    && !gui_config.render_jobs.is_empty()
                                {
                                    // Make sure we reset the stop flag
                                    render_should_stop.store(false, AtomicOrdering::Relaxed);

                                    let active_render_job = Arc::new(
                                        gui_config
                                            .render_jobs
                                            .remove(gui_config.current_render_job_idx),
                                    );
                                    // We only update this when we start a render to keep the last progress on screen
                                    gui_config.progress_num_blocks_samples =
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
                                    gui_config.active_render_job =
                                        Some((active_render_job, render_job_handle));
                                    *update_render_texture = true;
                                    *progress = 0;
                                }
                            }
                        });
                        ui.vertical_centered_justified(|ui| {
                            ui.set_enabled(gui_config.active_render_job.is_some());
                            if ui.button("⏹ Stop").clicked() {
                                if gui_config.active_render_job.is_some() {
                                    event_loop_proxy.send_event(TnkiEvent::EndRenderJob).ok();
                                }
                            }
                        });
                    });
                });

                ui.vertical_centered_justified(|ui| {
                    if let Some(num_blocks_samples) = gui_config.progress_num_blocks_samples {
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
                    if let Some(render_job) = gui_config
                        .render_jobs
                        .get_mut(gui_config.current_render_job_idx)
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
                    } else if let Some((active_job, _)) = &gui_config.active_render_job {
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
                if let Some(render_job) = gui_config
                    .render_jobs
                    .get_mut(gui_config.current_render_job_idx)
                {
                    render_job.set_testing(2.0).unwrap();
                }
            }

            ui.separator();

            ui.vertical_centered_justified(|ui| {
                if ui.button("❌ Quit").clicked() {
                    render_should_stop.store(true, AtomicOrdering::Relaxed);
                    gui_config
                        .active_render_job
                        .take()
                        .map(|(_, handle)| handle.join());
                    gui_config.should_quit = true;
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
