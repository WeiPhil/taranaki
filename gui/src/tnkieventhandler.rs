use std::{fs, path::PathBuf, time::Duration};

use egui_glow::egui_winit::winit;
use taranaki_core::{
    base::{
        bitmap::DataFormat,
        logger::{error, info},
    },
    renderjob::RenderJob,
};

use crate::tnkigui::TnkiGui;

/// Different types of events that are used to handle asyncronous jobs in the ui
#[derive(Debug)]
pub enum TnkiEvent {
    /// Save the active film to the disk
    SaveBitmapAs(PathBuf),
    /// Save the active scene configuration to the disk
    SaveSceneAs(PathBuf),
    /// A new texture update for the renderframe
    TextureUpdate(Vec<f32>),
    /// Adds a new render job to the gui
    AddRenderJob(Box<RenderJob>),
    /// Pass true if we should write the bitmap to the disk
    RenderJobEnd(bool),
    /// Wakes up and updates the gui (if any change)
    WakeUp(Duration),
    /// Stops any ongoing job and exits the gui
    Exit,
}

pub struct TnkiEventHandler;

impl TnkiEventHandler {
    pub fn handle_gui_event(
        tnki_event: TnkiEvent,
        event_loop_window_target: &winit::event_loop::EventLoopWindowTarget<TnkiEvent>,
        repaint_delay: &mut Duration,
        gui: &mut TnkiGui,
    ) {
        match tnki_event {
            TnkiEvent::AddRenderJob(render_job) => {
                if !gui.active_render_job_running() {
                    gui.add_render_job_as_active(*render_job);
                } else {
                    gui.add_render_job(*render_job);
                }
            }
            TnkiEvent::TextureUpdate(render_texture_data) => {
                gui.update_render_frame_texture(render_texture_data);
            }
            TnkiEvent::RenderJobEnd(write_bitmap) => gui.render_job_end(write_bitmap),
            TnkiEvent::SaveBitmapAs(output_filename) => {
                if let Some(active) = gui.active_render_job() {
                    let mut bitmap = active.film().create_bitmap_from_film();
                    info!("Writting {:?} to disk...", output_filename);
                    bitmap.write(
                        &output_filename,
                        active.film().output_format == DataFormat::Auto,
                    );
                    info!("Done!");
                } else {
                    error!("There is no active render job");
                }
            }
            TnkiEvent::SaveSceneAs(output_filename) => {
                if let Some(active) = gui.active_render_job() {
                    match toml::to_string_pretty(active.scene_config()) {
                        Ok(scene_config_string) => {
                            info!("Writting {:?} to disk...", output_filename);
                            if let Err(err) = fs::write(output_filename, scene_config_string) {
                                error!("Could not write scene configuration to disk: {}", err);
                            } else {
                                info!("Done!");
                            }
                        }
                        Err(err) => error!("Could not parse scene configuration : {}", err),
                    }
                } else {
                    error!("There is no active render job");
                }
            }
            TnkiEvent::Exit => {
                if let Some(active_render_job) = gui.active_render_job() {
                    active_render_job.interrupt();
                }
                event_loop_window_target.exit()
            }
            TnkiEvent::WakeUp(delay) => {
                *repaint_delay = delay;
            }
        }
    }
}
