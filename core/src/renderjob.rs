use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread::JoinHandle,
};

use crate::{
    base::{
        bitmap::DataFormat,
        configparsing::{ConfigurableUi, TnkiConfigId},
        UInt,
    },
    film::{Film, BLOCK_SIZE},
    renderer::TnkiEvent,
    samplers::{SamplerConfig, SamplerPlugin},
    scene::{Scene, SceneConfig, SceneEdit},
    sceneparser::SceneParser,
    sensors::SensorPlugin,
};

#[derive(Debug)]
pub struct RenderJob {
    /// Scene filename
    pub scene_filename: PathBuf,
    /// Ouput path of the render
    pub output_filename: PathBuf,
    /// The scene to render
    scene: Scene,
    /// The configuration of the scene to render
    scene_config: Option<SceneConfig>,
    /// Use single threaded? (debug)
    pub single_threaded: bool,
    /// The number of block times the sample count (only used to indicate progress)
    num_blocks_samples: usize,
    /// Indicator if the job should be stopped or not
    should_stop: Arc<AtomicBool>,
    /// Is this a job run in preview mode?
    pub preview_mode: bool,
}

impl RenderJob {
    pub fn new(
        scene_filename: PathBuf,
        output_filename: PathBuf,
        single_threaded: bool,
    ) -> RenderJob {
        let (scene, scene_config) = SceneParser::parse_scene_from_file(&scene_filename);

        // This is only used to get an estimate of the overall progress and should not be used for other purpose
        let num_blocks_samples = (scene
            .sensor
            .film()
            .sampling_bounds
            .extent()
            .fold(1, |acc, val| {
                acc * ((val as UInt + BLOCK_SIZE - 1) / BLOCK_SIZE)
            })
            * scene.sampler.sample_count() as UInt) as usize;

        RenderJob {
            scene_filename,
            output_filename,
            scene,
            scene_config: Some(scene_config),
            single_threaded,
            num_blocks_samples,
            should_stop: Arc::new(AtomicBool::new(false)),
            preview_mode: false,
        }
    }

    pub fn preview_mode(&self) -> bool {
        self.preview_mode
    }

    pub fn set_preview_mode(&mut self, preview_mode: bool) {
        self.preview_mode = preview_mode;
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
            .sampling_bounds
            .extent()
            .fold(1, |acc, val| {
                acc * ((val as UInt + BLOCK_SIZE - 1) / BLOCK_SIZE)
            })
            * self.scene.sampler.sample_count() as UInt) as usize;
    }

    /// Sets the image output filename for the current render job
    pub fn set_output_filename(&mut self, output_filename: PathBuf) {
        self.output_filename = output_filename;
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
    handle: Option<JoinHandle<Result<TnkiEvent, TnkiEvent>>>,
    scene_config: SceneConfig,
}

impl ActiveRenderJob {
    pub fn new(mut render_job: RenderJob) -> Self {
        let scene_config = render_job
            .take_scene_config()
            .expect("The render job has no Scene Configuration!");

        ActiveRenderJob {
            job: Arc::new(render_job),
            handle: None,
            scene_config,
        }
    }

    pub fn with_handle(self, handle: JoinHandle<Result<TnkiEvent, TnkiEvent>>) -> Self {
        ActiveRenderJob {
            handle: Some(handle),
            ..self
        }
    }

    /// Returns the interior job if no handle exists and only one mutable reference exists, otherwise panics
    pub fn unwrap_render_job(self) -> RenderJob {
        if self.handle.is_some() {
            panic!("Tried unwrapping a render job with an active handle");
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

    pub fn set_handle(&mut self, handle: JoinHandle<Result<TnkiEvent, TnkiEvent>>) {
        self.handle = Some(handle)
    }

    pub fn take_handle(&mut self) -> Option<JoinHandle<Result<TnkiEvent, TnkiEvent>>> {
        self.handle.take()
    }

    pub fn is_running(&self) -> bool {
        self.handle.is_some()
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

    pub fn sampler_configurable_ui(&mut self, ui: &mut egui::Ui, ctx: &egui::CtxRef) {
        let mut scene_edits = HashMap::new();
        egui::CollapsingHeader::new("Sampler")
            .default_open(true)
            .show(ui, |ui| match &mut self.scene_config.sampler {
                SamplerConfig::Independent(config) => {
                    config.configurable_ui(ui, ctx, &mut scene_edits)
                }
            });

        if let Some(job) = self.try_job_mut() {
            for (config_id, scene_edit) in scene_edits.drain() {
                job.scene_edit(scene_edit, config_id)
            }
            job.update_num_blocks_samples();
        }
    }

    /// Terminates the active render job by setting should_stop and joining.
    /// This might block for a very small time while the render thread is joined if it wasn't stopped before
    pub fn end_and_join(&mut self) {
        self.job.set_should_stop(true);
        // Join the thread to terminate the job
        if let Some(handle) = self.handle.take() {
            if let Ok(join_result) = handle.join() {
                match join_result {
                    Ok(TnkiEvent::RenderSuccess) => {}
                    Err(TnkiEvent::RenderInterrupted) => warn!(
                        "The render was interrupted, only a partial result will be written to disk"
                    ),
                    other => error!("Unspecified event handling for {:?}", other),
                }
            } else {
                error!("Could not join active render job")
            }
        }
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
    use crate::base::configparsing::ConfigurableUi;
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
