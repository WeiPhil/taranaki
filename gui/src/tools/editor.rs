use std::collections::HashMap;

use futures::executor::ThreadPool;
use glium::glutin::event_loop::EventLoopProxy;
use taranaki_core::{base::{
        configparsing::{ui::ConfigurableUi, TnkiConfigId},
        logger::{self, error, warn},
    }, film::{BLOCK_SIZE, PreviewModeConfig}, renderer::{self}, renderjob::{ActiveRenderJob, RenderJob}, scene::{SceneConfig, SceneEdit}};

use crate::{renderframe::RenderFrame, tnkieventhandler::TnkiEvent};

pub struct SceneEditor {
    raw_scene_config_text: Option<String>,
    editor_visible: bool,
    detached: bool,
    preview_mode: bool,
    preview_mode_config: PreviewModeConfig,
    auto_rebuild: bool,
    scene_edits: HashMap<TnkiConfigId, SceneEdit>,
    event_loop_proxy: EventLoopProxy<TnkiEvent>,
}

impl SceneEditor {
    pub fn new(event_loop_proxy: EventLoopProxy<TnkiEvent>) -> SceneEditor {
        SceneEditor {
            editor_visible: false,
            detached: false,
            raw_scene_config_text: None,
            preview_mode: false,
            preview_mode_config: PreviewModeConfig::new(3,1),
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

    pub fn update_raw_scene_editor(
        ctx: &egui::CtxRef,
        raw_scene_config_text: &mut Option<String>,
        event_loop_proxy: &EventLoopProxy<TnkiEvent>,
        active_render_job: &mut Option<ActiveRenderJob>,
    ) {
        let mut some_raw_scene = raw_scene_config_text.is_some();
        egui::Window::new("📝 Raw Scene Editor")
            .open(&mut some_raw_scene)
            .resizable(true)
            .vscroll(true)
            .default_height(500.0)
            .show(ctx, |ui| {
                ui.vertical(|ui| {
                    ui.label("Here you can edit the current scene manually.\nHowever, note that, when the changes are applied, the scene is entirely reloaded and will replace the active one.");
                    ui.separator();
 
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        let raw_scene_editable_string = raw_scene_config_text.as_mut().unwrap();
                        let num_spaces = format!("{}",raw_scene_editable_string.lines().count()).chars().count();
                        let line_numbering = raw_scene_editable_string.lines().enumerate().fold(String::from(""), |numbering,(i,_)| format!("{}{:>spaces$}\n",numbering,i,spaces=num_spaces));                  
                        ui.horizontal(|ui| {
                            ui.vertical(|ui|{
                                ui.add_space(2.25);
                                ui.label( line_numbering);
                            });
                            ui.vertical_centered_justified(|ui| {
                                ui.text_edit_multiline(raw_scene_config_text.as_mut().unwrap());
                            });
                        });
                    });
                    ui.separator();
                    ui.vertical_centered_justified(|ui| {
                        let mut valid_config = true;
                        if let Err(error) = toml::from_str::<SceneConfig>(raw_scene_config_text.as_ref().unwrap()){
                            ui.group(|ui|
                                ui.colored_label(egui::Color32::from_rgb(245, 182, 66), format!("Invalid configuration : {:}",error))
                            );
                            valid_config = false;
                        }
                        ui.scope(|ui| {
                            ui.set_enabled(valid_config);
                            if ui
                                .add(egui::Button::new("✔ Ok").text_color(egui::Color32::from_rgb(65, 150, 60)))
                                .on_disabled_hover_text("Invalid Configuration")
                                .clicked()
                            {
                                match toml::from_str::<SceneConfig>(&raw_scene_config_text.take().unwrap()) {
                                    Ok(mut scene_config) => {
                                        let active = active_render_job.take().unwrap();
                                        active.job.set_should_stop(true);

                                        scene_config.filename = active.scene_filename().into();
                                        let output_filename = active.job.output_filename.clone();
                                        // Simply load a new job and remove the active job
                                        event_loop_proxy
                                            .send_event(TnkiEvent::AddRenderJob(Box::new(
                                                RenderJob::new_from_config(scene_config, output_filename, false),
                                            )))
                                            .ok();
                                    }
                                    Err(error) => {
                                        error!("{:}", error)
                                    }
                                };
                            }
                        });
                        if ui
                            .add(
                                egui::Button::new("✖ Cancel")
                                    .text_color(egui::Color32::from_rgb(200, 100, 100)),
                            )
                            .clicked()
                        {
                            raw_scene_config_text.take();
                        }
                    });
                });
            });
        if !some_raw_scene {
            raw_scene_config_text.take();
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
        let editor_visible = &mut self.editor_visible;
        let detached = &mut self.detached;
        let preview_mode = &mut self.preview_mode;
        let auto_rebuild = &mut self.auto_rebuild;
        let scene_edits = &mut self.scene_edits;
        let event_loop_proxy = &self.event_loop_proxy;
        let preview_mode_config = &mut self.preview_mode_config;
        let raw_scene_config_text = &mut self.raw_scene_config_text;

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
                            job.set_preview_mode_config(Some(*preview_mode_config));
                            // Dummy edit to trigger a redraw
                            scene_edits.insert(TnkiConfigId::invalid(), Box::new(move |_, _| ()));
                        }
                    } else {
                        logger::set_initial_level();
                        if let Some(active) = active_render_job.as_mut() {
                            active.job.set_should_stop(true);
                            if let Some(job) = active.try_job_mut() {
                                job.set_preview_mode_config(None);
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
                            ui.label("Progressive steps").on_hover_text("How many frame at (adaptively) down sampled resolutions should be rendered before using the full resolution");
                            if ui
                                .add(
                                    egui::DragValue::new(&mut preview_mode_config.steps_left)
                                        .speed(1)
                                        .clamp_range(0..=(7-(preview_mode_config.down_sampling_factor as f32).log2() as u8)),
                                )
                                .changed()
                            {
                                // Dummy edit to trigger a redraw
                                scene_edits
                                    .insert(TnkiConfigId::invalid(), Box::new(move |_, _| ()));
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label("Down sampling factor").on_hover_text("The down sampling factor with respect to the target resolution");
                            if ui
                                .add(
                                    egui::DragValue::new(&mut preview_mode_config.down_sampling_factor)
                                        .speed(1)
                                        .clamp_range(1..=((BLOCK_SIZE-1) as u8)),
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

            ui.vertical_centered_justified(|ui| {
                // Reserve space for the detach button in attached mode
                if attached {
                    ui.set_max_height(ui.available_size().y - 45.0);
                }

                if let Some(active) = active_render_job.as_mut() {
                    if ui.button("📝 Raw Scene Editor").clicked() {
                        *raw_scene_config_text =
                            Some(toml::to_string_pretty(active.scene_config()).unwrap());
                    }

                    if active.job.scene().invalid_acceleration() {
                        if !*auto_rebuild {
                            ui.vertical_centered_justified(|ui| {
                                if ui
                                    .add(
                                        egui::Button::new("🔨 Invalid Scene : Click to rebuild 🔨")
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
                    if !active.job.scene().invalid_acceleration() && !active.job.scene().valid() {
                        ui.colored_label(
                            egui::Color32::from_rgb(200, 100, 100),
                            "🔨 Incomplete Scene 🔨",
                        )
                        .on_hover_text("You need at least one emitter and a shape");
                    }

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
                    .vscroll(true)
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
                    // Once the scene edits have been applied make sure the scene is still valid
                    if job.scene().valid() {
                        job.film_mut().clear();
                        job.update_num_blocks_samples();
                        job.set_preview_mode_config(Some(self.preview_mode_config));
                        *render_progress = 0;
                        active.set_running(true);

                        let render_job = active.job.clone();
                        let sender = active.progress_sender().clone();
                        executor.spawn_ok(async move {
                            // Make sure we reset the stop flag
                            render_job.set_should_stop(false);
                            renderer::render(render_job, Some(sender)).ok();
                        });
                    }
                }
            }
            if (!self.preview_mode || !active.job.scene().valid()) && !self.scene_edits.is_empty() {
                // If not in preview mode or the scene is currently invalid also apply the changes to the scene if possible
                if let Some(job) = active.try_job_mut() {
                    for (config_id, scene_edit) in self.scene_edits.drain() {
                        job.scene_edit(scene_edit, config_id)
                    }
                    job.update_num_blocks_samples();
                }
            }
        }
        // The raw scene editor window
        Self::update_raw_scene_editor(
            ctx,
            raw_scene_config_text,
            &self.event_loop_proxy,
            &mut active_render_job,
        );

        active_render_job
    }
}
