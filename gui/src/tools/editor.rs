use std::sync::{Arc, Mutex};

use glium::glutin::event_loop::EventLoopProxy;
use taranaki_core::{
    renderer::{RenderJob, TnkiEvent},
    scene::Scene,
};

pub struct SceneEditor {
    scene_config_text: String,
    editor_visible: bool,
    editable_render_job: Option<Mutex<Arc<RenderJob>>>,
    preview_edits: bool,
}

impl SceneEditor {
    pub fn new() -> SceneEditor {
        SceneEditor {
            editor_visible: false,
            scene_config_text: String::from("Load a scene to edit it"),
            editable_render_job: None,
            preview_edits: false,
        }
    }

    pub fn set_visible(&mut self, visible: bool) {
        self.editor_visible = visible;
    }

    pub fn set_current_render_job(&mut self, render_job: Arc<RenderJob>) {
        if let Some(config) = render_job.scene.config() {
            self.scene_config_text = toml::to_string_pretty(config).unwrap();
        }
        self.editable_render_job = Some(Mutex::new(render_job));
    }

    pub fn update(&mut self, ctx: &egui::CtxRef, event_loop_proxy: EventLoopProxy<TnkiEvent>) {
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
                    // if let Some(job) = &self.editable_render_job {
                    //     if let Ok(job) = job.lock() {
                    //         job.scene.update(ui, ctx);
                    //     }
                    // }
                });
            });
    }
}
