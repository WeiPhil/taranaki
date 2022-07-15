use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread::ThreadId,
    time::{Duration, Instant},
};

use crossbeam_channel::{unbounded, Receiver, Sender};

use crate::{
    base::{bbox::Bbox2i, bitmap::DataFormat},
    film::{Film, PreviewModeConfig},
    integrators::IntegratorInterface,
    scene::{Scene, SceneConfig, SceneEdit},
    sceneparser,
    sensors::SensorInterface,
};

#[derive(Debug)]
pub struct RenderJob {
    /// Ouput path of the render
    output_filename: PathBuf,
    /// The scene to render
    scene: Scene,
    /// The configuration of the scene to render (passed to the active render job when running)
    scene_config: Option<SceneConfig>,
    /// Use single threaded? (debug)
    single_threaded: bool,
    /// Indicator if the job should be stopped or not
    interrupted: Arc<AtomicBool>,
    /// An optional configuration when using the preview mode
    preview_mode_config: Option<PreviewModeConfig>,
}

/// The result of a successfull render
pub struct RenderSuccess;
/// The result of an incomplete render
pub enum RenderError {
    Interrupted,
}

pub enum ProgressReport {
    StartBlock((Bbox2i, ThreadId)),
    EndBlock((f32, ThreadId)),
    RenderEnd,
}

impl RenderJob {
    pub fn new<P: Into<PathBuf>>(
        scene_filename: P,
        output_filename: P,
        single_threaded: bool,
    ) -> RenderJob {
        let (scene, scene_config) = sceneparser::parse_scene_from_file(scene_filename);

        RenderJob {
            output_filename: output_filename.into(),
            scene,
            scene_config: Some(scene_config),
            single_threaded,
            interrupted: Arc::new(AtomicBool::new(false)),
            preview_mode_config: None,
        }
    }

    pub fn new_from_config<P: Into<PathBuf>>(
        scene_config: SceneConfig,
        output_filename: P,
        single_threaded: bool,
    ) -> RenderJob {
        // Save the current working directory
        let current_working_dir = std::env::current_dir().unwrap();

        // Set the working directory to the scene filename
        std::env::set_current_dir(
            scene_config
                .filename
                .parent()
                .expect("Scene filepath has no parent directory!"),
        )
        .expect("Could not set new working directory");

        // This is the only time we need to clone the scene config
        // The clone is consumed to generate the scene while the main configuration is kept
        // to further modify the scene through scene_edits.
        let scene = Scene::from(scene_config.clone());

        std::env::set_current_dir(current_working_dir)
            .expect("Could not set saved working directory");

        RenderJob {
            output_filename: output_filename.into(),
            scene,
            scene_config: Some(scene_config),
            single_threaded,
            interrupted: Arc::new(AtomicBool::new(false)),
            preview_mode_config: None,
        }
    }

    /// Entry point for any render with an optional argument in case the render is diplayed in the gui
    pub fn render(
        &self,
        progress_sender: Option<Sender<ProgressReport>>,
    ) -> Result<RenderSuccess, RenderError> {
        // We make sure the interrupted variable is reset
        self.interrupted.store(false, Ordering::SeqCst);
        self.scene()
            .integrator
            .render(self, progress_sender.as_ref())
    }

    pub fn preview_mode(&self) -> bool {
        self.preview_mode_config.is_some()
    }

    pub fn preview_mode_config(&self) -> Option<PreviewModeConfig> {
        self.preview_mode_config
    }

    pub fn set_preview_mode_config(&mut self, preview_mode_config: Option<PreviewModeConfig>) {
        self.preview_mode_config = preview_mode_config;
    }

    pub fn clone_interrupted(&self) -> Arc<AtomicBool> {
        self.interrupted.clone()
    }

    pub fn interrupted(&self) -> bool {
        self.interrupted.load(Ordering::SeqCst)
    }

    pub fn interrupt(&self) {
        self.interrupted.store(true, Ordering::SeqCst)
    }

    pub fn is_single_threaded(&self) -> bool {
        self.single_threaded
    }

    pub fn scene(&self) -> &Scene {
        &self.scene
    }

    pub fn apply_scene_edit(&mut self, scene_edit: SceneEdit) {
        scene_edit(&mut self.scene)
    }

    pub fn scene_config(&self) -> Option<&SceneConfig> {
        self.scene_config.as_ref()
    }

    pub fn take_scene_config(&mut self) -> Option<SceneConfig> {
        self.scene_config.take()
    }

    pub fn set_scene_config(&mut self, scene_config: SceneConfig) {
        self.scene_config = Some(scene_config);
    }

    /// Sets the image output filename for the current render job
    pub fn set_output_filename<P: Into<PathBuf>>(&mut self, output_filename: P) {
        self.output_filename = output_filename.into();
    }

    /// Return the output filename for the current render job
    pub fn output_filename(&self) -> &PathBuf {
        &self.output_filename
    }

    /// Reference to the scene's film
    pub fn film(&self) -> &Film {
        self.scene.sensor.film()
    }

    /// Mutable reference to the scene's film
    pub fn film_mut(&mut self) -> &mut Film {
        self.scene.sensor.film_mut()
    }
}

#[derive(Debug)]
pub struct ActiveRenderJob {
    job: Arc<RenderJob>,
    render_progress: (Sender<ProgressReport>, Receiver<ProgressReport>),
    scene_config: SceneConfig,
    last_render_time: Duration,
    start_render_time: Option<Instant>,
}

impl ActiveRenderJob {
    pub fn new(mut render_job: RenderJob) -> Self {
        let scene_config = render_job
            .take_scene_config()
            .expect("The render job has no Scene Configuration!");

        ActiveRenderJob {
            job: Arc::new(render_job),
            render_progress: unbounded(),
            scene_config,
            last_render_time: Duration::from_secs(0),
            start_render_time: None,
        }
    }

    /// Creates a new render job with an associated progress report sender
    /// that can be used safely to render in a separate thread
    pub fn spawn_render_job(&self) -> (Arc<RenderJob>, Option<Sender<ProgressReport>>) {
        (self.job.clone(), Some(self.render_progress.0.clone()))
    }

    pub fn output_filename(&self) -> &PathBuf {
        self.job.output_filename()
    }

    pub fn interrupted(&self) -> bool {
        self.job.interrupted()
    }

    pub fn is_single_threaded(&self) -> bool {
        self.job.single_threaded
    }

    /// Returns the interior job if no handle exists and only one mutable reference exists, otherwise panics
    pub fn unwrap_render_job(self) -> RenderJob {
        if self.is_running() {
            panic!("Tried unwrapping a running render job!");
        } else {
            let render_job_res = Arc::try_unwrap(self.job);
            match render_job_res {
                Ok(mut render_job) => {
                    render_job.set_scene_config(self.scene_config);
                    render_job
                }
                Err(_) => panic!(
                    "Tried unwrapping a render job with more than one mutable atomic reference"
                ),
            }
        }
    }

    /// Returns a mutable reference to the underlying scene if there is only a single
    /// strong reference to the render job. Otherwise, returns None
    pub fn try_job_mut(&mut self) -> Option<&mut RenderJob> {
        Arc::get_mut(&mut self.job)
    }

    pub fn set_scene_filename<P: Into<PathBuf>>(&mut self, scene_filename: P) {
        self.scene_config.filename = scene_filename.into();
    }

    pub fn scene_filename(&self) -> &PathBuf {
        &self.scene_config.filename
    }

    pub fn scene(&self) -> &Scene {
        &self.job.scene
    }

    pub fn interrupt(&self) {
        self.job.interrupt()
    }

    pub fn progress_receiver(&self) -> &Receiver<ProgressReport> {
        &self.render_progress.1
    }

    pub fn progress_sender(&self) -> &Sender<ProgressReport> {
        &self.render_progress.0
    }

    pub fn is_running(&self) -> bool {
        self.start_render_time.is_some()
    }

    pub fn set_running(&mut self, is_running: bool) {
        if is_running {
            self.start_render_time = Some(Instant::now());
        } else if let Some(start) = self.start_render_time {
            self.last_render_time = start.elapsed();
            self.start_render_time = None;
        }
    }

    pub fn last_render_time(&self) -> Duration {
        self.last_render_time
    }

    /// Reference to the scene's film
    pub fn film(&self) -> &Film {
        self.job.scene.sensor.film()
    }

    pub fn scene_config(&self) -> &SceneConfig {
        &self.scene_config
    }

    pub fn scene_config_mut(&mut self) -> &mut SceneConfig {
        &mut self.scene_config
    }

    /// Write the content of the film to disk
    pub fn write_bitmap(&self) {
        info!("Writting {:?} to disk...", self.job.output_filename);
        let mut bitmap = self.film().create_bitmap_from_film();
        bitmap.write(
            &self.job.output_filename,
            self.film().output_format == DataFormat::Auto,
        );
        let mut aov_bitmaps = self.film().create_aov_bitmaps_from_film();
        for bitmap in &mut aov_bitmaps {
            let mut filename = self.job.output_filename.to_owned();
            filename.set_file_name(format!(
                "{}_aov.{}",
                self.job
                    .output_filename
                    .file_stem()
                    .unwrap()
                    .to_str()
                    .unwrap(),
                self.job
                    .output_filename
                    .extension()
                    .unwrap()
                    .to_str()
                    .unwrap()
            ));
            info!("Writting AOV {:?} to disk...", filename);
            bitmap.write(&filename, self.film().output_format == DataFormat::Auto);
        }

        info!("Done!");
    }
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;
    use crate::base::configparsing::{ui::ConfigurableUi, TnkiConfigId};
    use std::collections::HashMap;

    impl ConfigurableUi for ActiveRenderJob {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::Context,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            self.scene_config.configurable_ui(ui, ctx, scene_edits);
            !scene_edits.is_empty()
        }
    }
}
