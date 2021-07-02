use std::collections::HashMap;

use futures::executor::ThreadPool;
use glium::glutin::event_loop::EventLoopProxy;
use taranaki_core::{
    base::{
        bbox::Bbox2f,
        configparsing::{ConfigurableUi, TnkiConfigId},
        logger,
    },
    renderer::TnkiEvent,
    renderjob::ActiveRenderJob,
    scene::SceneEdit,
};

pub struct SceneEditor {
    scene_config_text: String,
    editor_visible: bool,
    detached: bool,
    preview_mode: bool,
    scene_edits: HashMap<TnkiConfigId, SceneEdit>,
}

impl SceneEditor {
    pub fn new() -> SceneEditor {
        SceneEditor {
            editor_visible: false,
            detached: false,
            scene_config_text: String::from("Load a scene to edit it"),
            preview_mode: false,
            scene_edits: HashMap::new(),
        }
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

    pub fn update(
        &mut self,
        ctx: &egui::CtxRef,
        event_loop_proxy: EventLoopProxy<TnkiEvent>,
        mut active_render_job: Option<ActiveRenderJob>,
        render_texture_padding: &mut Bbox2f,
        executor: &ThreadPool,
    ) -> Option<ActiveRenderJob> {
        let attached = !self.detached;
        let editor_text = &mut self.scene_config_text;
        let editor_visible = &mut self.editor_visible;
        let detached = &mut self.detached;
        let preview_mode = &mut self.preview_mode;
        let scene_edits = &mut self.scene_edits;

        let mut editor_content = |ui: &mut egui::Ui| {
            if ui.checkbox(preview_mode, "Preview Mode").changed() {
                if *preview_mode {
                    logger::set_error_level();
                    if let Some(active) = &mut active_render_job {
                        if let Some(job) = active.try_job_mut() {
                            job.set_preview_mode(true);
                            event_loop_proxy
                                .send_event(TnkiEvent::StartRenderJob(active.job.clone()))
                                .ok();
                        }
                    }
                } else {
                    logger::set_initial_level();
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
            render_texture_padding.max.x = right_padding;
        }

        if let Some(active) = &mut active_render_job {
            // If in preview mode and there were changes, stop the previous job
            // and update the scene while clearing the film
            if self.preview_mode && !self.scene_edits.is_empty() {
                active.job.set_should_stop(true);
                // Join the thread to terminate the job
                let active_handle = active.take_handle();
                if let Some(handle) = active_handle {
                    executor.spawn_ok(async move {
                        handle.join().ok();
                    });
                }

                if let Some(job) = active.try_job_mut() {
                    for (config_id, scene_edit) in self.scene_edits.drain() {
                        job.scene_edit(scene_edit, config_id)
                    }
                    job.film_mut().clear();
                    job.update_num_blocks_samples();

                    job.set_preview_mode(true);
                    event_loop_proxy
                        .send_event(TnkiEvent::StartRenderJob(active.job.clone()))
                        .ok();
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
