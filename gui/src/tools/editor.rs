use std::{sync::Arc, thread};

use glium::glutin::event_loop::EventLoopProxy;
use taranaki_core::{renderer::TnkiEvent, renderjob::ActiveRenderJob, scene::Scene};

pub struct SceneEditor {
    scene_config_text: String,
    editor_visible: bool,
    preview_edits: bool,
}

impl SceneEditor {
    pub fn new() -> SceneEditor {
        SceneEditor {
            editor_visible: false,
            scene_config_text: String::from("Load a scene to edit it"),
            preview_edits: false,
        }
    }

    pub fn set_visible(&mut self, visible: bool) {
        self.editor_visible = visible;
    }

    pub fn set_active_scene(&mut self, scene: &Scene) {
        if let Some(config) = scene.config() {
            self.scene_config_text = toml::to_string_pretty(config).unwrap();
        }
    }

    pub fn update(
        &mut self,
        ctx: &egui::CtxRef,
        event_loop_proxy: EventLoopProxy<TnkiEvent>,
        mut active_render_job: Option<ActiveRenderJob>,
    ) -> Option<ActiveRenderJob> {
        let editor_text = &mut self.scene_config_text;
        let editor_visible = &mut self.editor_visible;
        let preview_edits = &mut self.preview_edits;
        egui::Window::new("Scene Editor")
            .open(editor_visible)
            .resizable(true)
            .scroll(true)
            .show(ctx, |ui| {
                ui.set_min_height(400.0);
                ui.vertical_centered_justified(|ui| {
                    ui.add(egui::Checkbox::new(
                        preview_edits,
                        "Preview Mode (Experimental)",
                    ));
                    egui::CollapsingHeader::new("Scene Configuration File").show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(editor_text)
                                .code_editor()
                                .lock_focus(true),
                        );
                    });
                    if let Some(active) = &mut active_render_job {
                        if *preview_edits {
                            let handle_option = active.take_handle();
                            thread::spawn(move || handle_option.map(|handle| handle.join()));
                        }
                        let mut update_scene = false;
                        Arc::get_mut(&mut active.job).map(|job| {
                            job.scene.update(ui, ctx);
                            if job.scene.changed() {
                                update_scene = true;
                                job.scene.set_changed(false);
                                job.film_mut().clear();
                            }
                        });
                        if *preview_edits && update_scene {
                            event_loop_proxy
                                .send_event(TnkiEvent::StartRenderJob(active.job.clone()))
                                .ok();
                        }
                    }
                });
            });
        active_render_job
    }
}
