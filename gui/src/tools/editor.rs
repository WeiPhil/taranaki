use taranaki_core::{base::configparsing::ConfigUi, renderer::RenderJob, scene::Scene};

pub struct SceneEditor {
    scene_config_text: String,
    editor_visible: bool,
}

impl SceneEditor {
    pub fn new() -> SceneEditor {
        SceneEditor {
            editor_visible: false,
            scene_config_text: String::from("Load a scene to edit it"),
        }
    }

    pub fn set_visible(&mut self, visible: bool) {
        self.editor_visible = visible;
    }

    pub fn set_current_scene(&mut self, scene: &Scene) {
        self.editor_visible = self.editor_visible;
        self.scene_config_text = toml::to_string_pretty(&scene.config).unwrap();
    }

    pub fn update(&mut self, ctx: &egui::CtxRef, current_job: Option<&mut RenderJob>) {
        let editor_text = &mut self.scene_config_text;
        let editor_visible = &mut self.editor_visible;

        egui::Window::new("Scene Editor")
            .open(editor_visible)
            .resizable(true)
            .scroll(true)
            .show(ctx, |ui| {
                ui.set_min_height(400.0);
                ui.vertical_centered_justified(|ui| {
                    egui::CollapsingHeader::new("Scene Configuration File").show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(editor_text)
                                .code_editor()
                                .lock_focus(true),
                        );
                    });
                    if let Some(job) = current_job {
                        job.scene.config.configurable_ui(ui, ctx);
                        if ui.button("Brute-Force Rebuild!").clicked() {
                            job.scene.rebuild();
                        }
                    }
                });
            });
    }
}
