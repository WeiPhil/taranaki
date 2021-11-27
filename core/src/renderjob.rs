use std::{
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread::ThreadId,
    time::{Duration, Instant},
};

use crossbeam_channel::{unbounded, Receiver, Sender};

use crate::{
    base::{bbox::Bbox2i, bitmap::DataFormat, configparsing::TnkiConfigId, UInt},
    film::{Film, PreviewModeConfig, BLOCK_SIZE},
    integrators::IntegratorInterface,
    samplers::SamplerInterface,
    scene::{Scene, SceneConfig, SceneEdit},
    sceneparser::SceneParser,
    sensors::SensorInterface,
};

#[derive(Debug)]
pub struct RenderJob {
    /// Ouput path of the render
    pub output_filename: PathBuf,
    /// The scene to render
    scene: Scene,
    /// The configuration of the scene to render (passed to the active render job when running)
    scene_config: Option<SceneConfig>,
    /// Use single threaded? (debug)
    pub single_threaded: bool,
    /// The number of block times the sample count (only used to indicate progress)
    num_blocks_samples: usize,
    /// Indicator if the job should be stopped or not
    should_stop: Arc<AtomicBool>,
    /// An optional configuration when using the preview mode
    preview_mode_config: Option<PreviewModeConfig>,
}

/// The result of a successfull render
pub struct RenderSuccess;
/// The result of an incomplete render
pub enum RenderError {
    Interrupted,
}

pub enum ProgressData {
    StartBlock((Bbox2i, ThreadId)),
    EndBlock((usize, ThreadId)),
}

impl RenderJob {
    pub fn new<P: Into<PathBuf>>(
        scene_filename: P,
        output_filename: P,
        single_threaded: bool,
    ) -> RenderJob {
        let (scene, scene_config) = SceneParser::parse_scene_from_file(scene_filename);

        // This is only used to get an estimate of the overall progress and should not be used for other purpose
        let num_blocks_samples = (scene
            .sensor
            .film()
            .sampling_bounds()
            .extent()
            .fold(1, |acc, val| {
                acc * ((val as UInt + BLOCK_SIZE - 1) / BLOCK_SIZE)
            })
            * scene.sampler.samples_per_pixel() as UInt) as usize;

        RenderJob {
            output_filename: output_filename.into(),
            scene,
            scene_config: Some(scene_config),
            single_threaded,
            num_blocks_samples,
            should_stop: Arc::new(AtomicBool::new(false)),
            preview_mode_config: None,
        }
    }

    pub fn new_from_config<P: Into<PathBuf>>(
        mut scene_config: SceneConfig,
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

        let scene = Scene::new(&mut scene_config);

        std::env::set_current_dir(current_working_dir)
            .expect("Could not set saved working directory");

        // This is only used to get an estimate of the overall progress and should not be used for other purpose
        let num_blocks_samples = (scene
            .sensor
            .film()
            .sampling_bounds()
            .extent()
            .fold(1, |acc, val| {
                acc * ((val as UInt + BLOCK_SIZE - 1) / BLOCK_SIZE)
            })
            * scene.sampler.samples_per_pixel() as UInt) as usize;

        RenderJob {
            output_filename: output_filename.into(),
            scene,
            scene_config: Some(scene_config),
            single_threaded,
            num_blocks_samples,
            should_stop: Arc::new(AtomicBool::new(false)),
            preview_mode_config: None,
        }
    }

    /// Entry point for any render with an optional argument in case the render is diplayed in the gui
    pub fn render(
        &self,
        progress_sender: Option<Sender<ProgressData>>,
    ) -> Result<RenderSuccess, RenderError> {
        self.scene()
            .integrator
            .render(&self, progress_sender.as_ref())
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

    pub fn clone_should_stop(&self) -> Arc<AtomicBool> {
        self.should_stop.clone()
    }

    pub fn should_stop(&self) -> bool {
        self.should_stop.load(Ordering::Relaxed)
    }

    pub fn set_should_stop(&self, should_stop: bool) {
        self.should_stop.store(should_stop, Ordering::Relaxed)
    }

    pub fn scene(&self) -> &Scene {
        &self.scene
    }

    pub fn scene_edit(&mut self, scene_edit: SceneEdit, config_id: TnkiConfigId) {
        scene_edit(&mut self.scene, config_id)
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

    /// Get the number of blocks times max sample count (only suited for progress indication)
    pub fn num_blocks_samples(&self) -> usize {
        self.num_blocks_samples
    }

    /// Get the number of blocks times max sample count (only suited for progress indication)
    pub fn update_num_blocks_samples(&mut self) {
        self.num_blocks_samples = (self
            .scene
            .sensor
            .film()
            .sampling_bounds()
            .extent()
            .fold(1, |acc, val| {
                acc * ((val as UInt + BLOCK_SIZE - 1) / BLOCK_SIZE)
            })
            * self.scene.sampler.samples_per_pixel() as UInt)
            as usize;
    }

    /// Sets the image output filename for the current render job
    pub fn set_output_filename<P: Into<PathBuf>>(&mut self, output_filename: P) {
        self.output_filename = output_filename.into();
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
    pub job: Arc<RenderJob>,
    render_progress: (Sender<ProgressData>, Receiver<ProgressData>),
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

    pub fn scene_filename(&self) -> &Path {
        self.scene_config.filename.as_path()
    }

    pub fn progress_receiver(&self) -> &Receiver<ProgressData> {
        &self.render_progress.1
    }

    pub fn progress_sender(&self) -> &Sender<ProgressData> {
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

    /// Get the number of blocks times max sample count (only suited for progress indication)
    pub fn num_blocks_samples(&self) -> usize {
        self.job.num_blocks_samples()
    }

    /// Reference to the scene's film
    pub fn film(&self) -> &Film {
        self.job.scene.sensor.film()
    }

    pub fn scene_config(&self) -> &SceneConfig {
        &self.scene_config
    }

    /// Write the content of the film to disk
    pub fn write_bitmap(&self) {
        info!("Writting {:?} to disk...", self.job.output_filename);
        let mut bitmap = self.film().create_bitmap_from_film();
        bitmap.write(
            &self.job.output_filename,
            self.film().output_format == DataFormat::Auto,
        );

        info!("Done!");
    }
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;
    use crate::base::configparsing::ui::ConfigurableUi;
    use std::collections::HashMap;

    impl ConfigurableUi for ActiveRenderJob {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            self.scene_config.configurable_ui(ui, ctx, scene_edits);
            !scene_edits.is_empty()
        }
    }
}
