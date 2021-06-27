use std::{path::PathBuf, sync::Arc, thread::JoinHandle};

use crate::{
    base::UInt,
    film::{Film, BLOCK_SIZE},
    renderer::TnkiEvent,
    samplers::SamplerPlugin,
    scene::Scene,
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
    pub scene: Scene,
    /// Use single threaded? (debug)
    pub single_threaded: bool,
    /// The number of block times the sample count (only used to indicate progress)
    num_blocks_samples: usize,
}

impl RenderJob {
    pub fn new(
        scene_filename: PathBuf,
        output_filename: PathBuf,
        single_threaded: bool,
    ) -> RenderJob {
        let scene = SceneParser::parse_scene_from_file(&scene_filename);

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
            single_threaded,
            num_blocks_samples,
        }
    }

    /// Get the number of blocks times max sample count (only suited for progress indication)
    pub fn num_blocks_samples(&self) -> usize {
        self.num_blocks_samples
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

pub struct ActiveRenderJob {
    pub job: Arc<RenderJob>,
    handle: Option<JoinHandle<Result<TnkiEvent, TnkiEvent>>>,
}

impl ActiveRenderJob {
    pub fn new(render_job: Arc<RenderJob>) -> Self {
        ActiveRenderJob {
            job: render_job,
            handle: None,
        }
    }

    pub fn with_handle(self, handle: JoinHandle<Result<TnkiEvent, TnkiEvent>>) -> Self {
        ActiveRenderJob {
            handle: Some(handle),
            ..self
        }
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
}
