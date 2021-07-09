use std::collections::HashMap;

use futures::executor::ThreadPool;
use glium::glutin::event_loop::EventLoopProxy;
use taranaki_core::{
    base::{
        configparsing::{ui::ConfigurableUi, TnkiConfigId},
        logger::{self, warn},
    },
    film::BLOCK_SIZE,
    renderer::{self},
    renderjob::ActiveRenderJob,
    scene::SceneEdit,
};

use crate::{renderframe::RenderFrame, tnkieventhandler::TnkiEvent};

pub struct SceneEditor {
    scene_config_text: String,
    editor_visible: bool,
    detached: bool,
    preview_mode: bool,
    preview_steps: i8,
    auto_rebuild: bool,
    scene_edits: HashMap<TnkiConfigId, SceneEdit>,
    event_loop_proxy: EventLoopProxy<TnkiEvent>,
}

impl SceneEditor {
    pub fn new(event_loop_proxy: EventLoopProxy<TnkiEvent>) -> SceneEditor {
        SceneEditor {
            editor_visible: false,
            detached: false,
            scene_config_text: String::from("Load a scene to edit it"),
            preview_mode: false,
            preview_steps: 3,
            auto_rebuild: false,
            scene_edits: HashMap::new(),
            event_loop_proxy,
        }
    }

    pub fn visible(&self) -> bool {
        self.editor_visible
    }

    pub fn set_visible(&mut self, visible: bool) {
        self.editor_visible = visible;
    }

    pub fn set_active_render_job(&mut self, active_render_job: &ActiveRenderJob) {
        self.scene_config_text = toml::to_string_pretty(active_render_job.scene_config()).unwrap();
    }

    pub fn scene_edits_mut(&mut self) -> &mut HashMap<TnkiConfigId, SceneEdit> {
        &mut self.scene_edits
    }

    pub fn preview_mode(&self) -> bool {
        self.preview_mode
    }

    pub fn stop_preview(&mut self, active_render_job: Option<&mut ActiveRenderJob>) {
        if self.preview_mode {
            if let Some(active) = active_render_job {
                active.job.set_should_stop(true);
                active.set_running(false);
                self.event_loop_proxy
                    .send_event(TnkiEvent::RenderJobEnd(false))
                    .ok();
            }
        }
    }

    pub fn update(
        &mut self,
        ctx: &egui::CtxRef,
        mut active_render_job: Option<ActiveRenderJob>,
        render_frame: &mut RenderFrame,
        executor: &ThreadPool,
        render_progress: &mut usize,
    ) -> Option<ActiveRenderJob> {
        let attached = !self.detached;
        let editor_text = &mut self.scene_config_text;
        let editor_visible = &mut self.editor_visible;
        let detached = &mut self.detached;
        let preview_mode = &mut self.preview_mode;
        let auto_rebuild = &mut self.auto_rebuild;
        let scene_edits = &mut self.scene_edits;
        let event_loop_proxy = &self.event_loop_proxy;
        let preview_steps = &mut self.preview_steps;

        let mut editor_content = |ui: &mut egui::Ui| {
            ui.vertical(|ui| {
                if ui.checkbox(preview_mode, "Preview Mode").clicked() {
                    // This part cannot be abstracted in the set_preview_mode function because
                    // the closure needs a single access on self
                    if *preview_mode {
                        warn!("Running in preview mode : info! and warn! logging disabled");
                        logger::set_error_level();
                        if let Some(job) = active_render_job
                            .as_mut()
                            .and_then(|active| active.try_job_mut())
                        {
                            job.set_preview_mode(Some(*preview_steps));
                            // Dummy edit to trigger a redraw
                            scene_edits.insert(TnkiConfigId::invalid(), Box::new(move |_, _| ()));
                        }
                    } else {
                        logger::set_initial_level();
                        if let Some(active) = active_render_job.as_mut() {
                            active.job.set_should_stop(true);
                            if let Some(job) = active.try_job_mut() {
                                job.set_preview_mode(None);
                            }
                            active.set_running(false);
                            event_loop_proxy
                                .send_event(TnkiEvent::RenderJobEnd(false))
                                .ok();
                        }
                    }
                }
                if *preview_mode {
                    ui.indent("preview_mod_settings", |ui| {
                        ui.horizontal(|ui| {
                            ui.label("Progressive steps ").on_hover_text("How many progressions at (adaptively) smaller resolutions should be rendered before using the full resolution");
                            if ui
                                .add(
                                    egui::DragValue::new(preview_steps)
                                        .speed(1)
                                        .clamp_range(0..=((BLOCK_SIZE as f32).log(2.0) as i8 - 1)),
                                )
                                .changed()
                            {
                                // Dummy edit to trigger a redraw
                                scene_edits
                                    .insert(TnkiConfigId::invalid(), Box::new(move |_, _| ()));
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.checkbox(auto_rebuild, "Auto-rebuild invalid scene")
                                .on_hover_ui(|ui| {
                                    ui.colored_label(
                                        egui::Color32::from_rgb(245, 182, 66),
                                        "This should only be used for simple scenes",
                                    );
                                });
                        });
                    });
                }
            });

            if let Some(active) = active_render_job.as_ref() {
                if active.job.scene().invalid() {
                    if !*auto_rebuild {
                        ui.vertical_centered_justified(|ui| {
                            if ui
                                .add(
                                    egui::Button::new("🔨 Invalid Scene! Click to rebuild 🔨")
                                        .text_color(egui::Color32::from_rgb(200, 100, 100)),
                                )
                                .clicked()
                            {
                                scene_edits.insert(
                                    TnkiConfigId::invalid(),
                                    Box::new(move |scene, _| scene.rebuild_acceleration()),
                                );
                            }
                        });
                    } else {
                        scene_edits.insert(
                            TnkiConfigId::invalid(),
                            Box::new(move |scene, _| scene.rebuild_acceleration()),
                        );
                    }
                }
            }

            ui.vertical_centered_justified(|ui| {
                // Reserve space for the detach button in attached mode
                if attached {
                    ui.set_max_height(ui.available_size().y - 45.0);
                }
                egui::CollapsingHeader::new("Scene Configuration File").show(ui, |ui| {
                    egui::ScrollArea::auto_sized().show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(editor_text)
                                .code_editor()
                                .lock_focus(true),
                        );
                    });
                });
                if let Some(active) = &mut active_render_job {
                    active.configurable_ui(ui, ctx, scene_edits);
                }
            })
        };

        let mut right_padding = 0.0;

        if *editor_visible {
            if *detached {
                egui::Window::new(" ✏ Scene Editor")
                    .open(editor_visible)
                    .resizable(true)
                    .scroll(true)
                    .show(ctx, |ui| {
                        editor_content(ui);
                        ui.separator();
                        ui.add_space(2.0);
                        ui.vertical_centered_justified(|ui| {
                            if ui.button("⤵🗖").on_hover_text("Attach").clicked() {
                                *detached = false;
                            }
                        });
                        ui.add_space(2.0);
                    });
                // If the window was closed we make sure to use the right pannel again
                if !*editor_visible {
                    *detached = false;
                }
            } else {
                let editor_rect = egui::SidePanel::right("Scene Editor")
                    .default_width(300.0)
                    .show(ctx, |ui| {
                        ui.add_space(4.0);
                        ui.vertical_centered(|ui| {
                            ui.heading(" ✏ Scene Editor");
                        });

                        ui.separator();
                        editor_content(ui);
                        ui.add_space(ui.available_size().y - 40.0);
                        ui.separator();
                        ui.vertical_centered_justified(|ui| {
                            if ui.button("⤴🗖").on_hover_text("Detach").clicked() {
                                *detached = true;
                            }
                        });
                    })
                    .response
                    .rect;
                right_padding = editor_rect.max.x - editor_rect.min.x + 1.0;
            }
        }
        render_frame.render_texture_padding.max.x = right_padding;

        if let Some(active) = &mut active_render_job {
            // If in preview mode and there were changes, stop the previous job
            // and update the scene while clearing the film
            if self.preview_mode && !self.scene_edits.is_empty() {
                active.job.set_should_stop(true);

                if let Some(job) = active.try_job_mut() {
                    for (config_id, scene_edit) in self.scene_edits.drain() {
                        job.scene_edit(scene_edit, config_id)
                    }
                    job.film_mut().clear();
                    job.update_num_blocks_samples();
                    job.set_preview_mode(Some(self.preview_steps));
                    *render_progress = 0;
                    active.set_running(true);

                    // Make sure we reset the stop flag
                    let render_job = active.job.clone();
                    let sender = active.progress_sender().clone();
                    executor.spawn_ok(async move {
                        render_job.set_should_stop(false);
                        renderer::render(render_job, Some(sender)).ok();
                    });
                }
            }
            if !self.preview_mode && !self.scene_edits.is_empty() {
                // If not in preview mode also apply the changes to the scene if possible
                if let Some(job) = active.try_job_mut() {
                    for (config_id, scene_edit) in self.scene_edits.drain() {
                        job.scene_edit(scene_edit, config_id)
                    }
                    job.update_num_blocks_samples();
                }
            }
        }
        active_render_job
    }
}
