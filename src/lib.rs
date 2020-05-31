/// Extern crates used
#[macro_use]
extern crate smallvec;
extern crate exr;
extern crate image;
#[macro_use]
extern crate log;
extern crate nalgebra as na;
extern crate rand;
extern crate rand_pcg;

/// Main structure
pub mod core;
pub mod utils;

/// Render Process
use crate::core::sensors::*;
use crate::utils::{scenes::*, vector::*, Float, UInt};

use crate::core::{
    integrators::{raytracer::Raytracer, raytracerlight::RaytracerLight, Integrator::*},
    renderer::Renderer,
};
use std::sync::Arc;
pub struct RenderConfiguration {
    pub im_width: UInt,
    pub im_height: UInt,
    pub ratio: Float,
    pub spp: UInt,
    pub max_depth: UInt,
    pub output_filename: String,
    pub single_threaded: bool,
    pub progressive: bool,
}

impl RenderConfiguration {
    pub fn new(
        im_width: UInt,
        im_height: UInt,
        spp: UInt,
        max_depth: UInt,
        output_filename: String,
        single_threaded: bool,
        progressive: bool,
    ) -> RenderConfiguration {
        RenderConfiguration {
            im_width,
            im_height,
            ratio: im_width as Float / im_height as Float,
            spp,
            max_depth,
            output_filename,
            single_threaded,
            progressive,
        }
    }
}

pub fn render(config: RenderConfiguration) {
    let world = cornell_box(); //cornell_box();

    // Camera setup
    // let sensor = Thinlens::new(
    //     Vector3f::new(13.0, 2.0, 3.0),
    //     Vector3f::new(0.0, 0.0, 0.0),
    //     Vector3f::new(0.0, 1.0, 0.0),
    //     40.0,
    //     config.ratio,
    //     0.1,
    //     10.0,
    // )
    // .with_time(0.0, 1.0);

    // cornell box view
    let sensor = Thinlens::new(
        Vector3f::new(278.0, 278.0, -800.0),
        Vector3f::new(278.0, 278.0, 0.0),
        Vector3f::new(0.0, 1.0, 0.0),
        40.0,
        config.ratio,
        0.0,
        10.0,
    )
    .with_time(0.0, 1.0);

    let renderer = Renderer {
        sensor: Arc::new(sensor),
        use_progressive: config.progressive,
        integrator: SamplingIntegrator(Arc::new(RaytracerLight::new(Color3f::zeros()))),
        config: config,
        scene: world,
    };

    renderer.render();
}
