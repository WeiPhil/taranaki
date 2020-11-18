/// Extern crates used
#[macro_use]
extern crate smallvec;
extern crate exr;
extern crate image;
#[macro_use]
extern crate log;
extern crate approx;
extern crate nalgebra as na;
extern crate rand;
extern crate rand_pcg;
extern crate superslice;
extern crate tobj;

pub mod core;
pub mod utils;

use crate::utils::{Float, UInt};

use crate::core::{renderer::Renderer, scene::Scene};

pub struct RenderConfiguration {
    pub im_width: UInt,
    pub im_height: UInt,
    pub aspect_ratio: Float,
    pub spp: UInt,
    pub max_depth: UInt,
    pub scene_name: String,
    pub output_filename: String,
    pub single_threaded: bool,
    pub progressive: bool,
    pub debug_pixel: Option<(UInt, UInt)>,
}

impl RenderConfiguration {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        im_width: UInt,
        im_height: UInt,
        spp: UInt,
        max_depth: UInt,
        scene_name: String,
        output_filename: String,
        single_threaded: bool,
        progressive: bool,
        debug_pixel: Option<(UInt, UInt)>,
    ) -> RenderConfiguration {
        RenderConfiguration {
            im_width,
            im_height,
            aspect_ratio: im_width as Float / im_height as Float,
            spp,
            max_depth,
            scene_name,
            output_filename,
            single_threaded,
            progressive,
            debug_pixel,
        }
    }
}

pub fn render(config: RenderConfiguration) {
    let test_scene = Scene::from_config(&config);

    let renderer = Renderer {
        use_progressive: config.progressive,
        config,
        scene: test_scene,
    };

    renderer.render();
}
