use glium::glutin::event_loop::EventLoopProxy;
use taranaki_core::{
    base::configparsing::ConfigurableUi, renderer::TnkiEvent, renderjob::ActiveRenderJob,
    scene::SceneEdit, sensors::SensorPlugin,
};

pub struct SceneEditor {
    scene_config_text: String,
    editor_visible: bool,
    preview_edits: bool,
    scene_edits: Vec<SceneEdit>,
}

impl SceneEditor {
    pub fn new() -> SceneEditor {
        SceneEditor {
            editor_visible: false,
            scene_config_text: String::from("Load a scene to edit it"),
            preview_edits: false,
            scene_edits: Vec::new(),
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
        let preview_edits = &mut self.preview_edits;
        let scene_edits = &mut self.scene_edits;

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
                        active.configurable_ui(ui, ctx, scene_edits);
                    }
                });
            });

        if let Some(active) = &mut active_render_job {
            if *preview_edits && !self.scene_edits.is_empty() {
                active.end_and_join();

                if let Some(scene) = active.try_scene_mut() {
                    scene.sensor.film_mut().clear();
                    while let Some(scene_edit) = self.scene_edits.pop() {
                        scene_edit(scene);
                    }

                    event_loop_proxy
                        .send_event(TnkiEvent::StartRenderJob(active.job.clone()))
                        .ok();
                }
            }
        }
        active_render_job
    }
}
