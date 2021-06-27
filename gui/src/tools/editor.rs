use std::{collections::HashMap, thread};

use glium::glutin::event_loop::EventLoopProxy;
use taranaki_core::{
    base::{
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
    preview_mode: bool,
    scene_edits: HashMap<TnkiConfigId, SceneEdit>,
}

impl SceneEditor {
    pub fn new() -> SceneEditor {
        SceneEditor {
            editor_visible: false,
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

    pub fn update(
        &mut self,
        ctx: &egui::CtxRef,
        event_loop_proxy: EventLoopProxy<TnkiEvent>,
        mut active_render_job: Option<ActiveRenderJob>,
    ) -> Option<ActiveRenderJob> {
        let editor_text = &mut self.scene_config_text;
        let editor_visible = &mut self.editor_visible;
        let preview_mode = &mut self.preview_mode;
        let scene_edits = &mut self.scene_edits;

        egui::Window::new("Scene Editor")
            .open(editor_visible)
            .resizable(true)
            .scroll(true)
            .show(ctx, |ui| {
                ui.set_min_height(400.0);
                ui.vertical_centered_justified(|ui| {
                    if ui
                        .add(egui::Checkbox::new(
                            preview_mode,
                            "Preview Mode (Experimental)",
                        ))
                        .changed()
                    {
                        if *preview_mode {
                            logger::set_error_level();
                        } else {
                            logger::set_initial_level();
                        }
                    };

                    egui::CollapsingHeader::new("Scene Configuration File").show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(editor_text)
                                .code_editor()
                                .lock_focus(true),
                        );
                    });
                    if let Some(active) = &mut active_render_job {
                        active.configurable_ui(ui, ctx, scene_edits);
                    }
                });
            });

        if let Some(active) = &mut active_render_job {
            if self.preview_mode && !self.scene_edits.is_empty() {
                active.job.set_should_stop(true);
                // Join the thread to terminate the job
                let active_handle = active.take_handle();
                if let Some(handle) = active_handle {
                    thread::spawn(|| handle.join());
                }

                if let Some(job) = active.try_job_mut() {
                    job.film_mut().clear();
                    for (config_id, scene_edit) in self.scene_edits.drain() {
                        job.scene_edit(scene_edit, config_id)
                    }

                    job.set_preview_mode(true);
                    event_loop_proxy
                        .send_event(TnkiEvent::StartRenderJob(active.job.clone()))
                        .ok();
                }
            }
        }
        active_render_job
    }
}
