/// Extern crates used
extern crate nalgebra as na;
extern crate rand;
extern crate rand_pcg;

/// Main structure
mod core;
mod utils;

/// Render Process
use crate::core::{camera::Camera, integrator::trace_ray};
use crate::utils::{
    image::write_pixel, random::PCG32, scenes::random_scene, vector::*, Float, UInt,
};

use std::{
    fs::File,
    io::{BufWriter, Write},
};

pub fn render(config: RenderConfiguration) {
    let file = File::create(config.output_filename).expect("Problem creating the file");
    // Using a BufWriter is ESSENTIAL, this speeds up the writting process to the file by 10 easilly
    let mut buf = BufWriter::new(file);

    buf.write_all(format!("P3\n{} {}\n255\n", config.im_width, config.im_height).as_bytes())
        .unwrap();

    // Camera setup
    let camera = Camera::new(
        Vector3f::new(13.0, 2.0, 3.0),
        Vector3f::new(0.0, 0.0, 0.0),
        Vector3f::new(0.0, 1.0, 0.0),
        20.0,
        config.ratio,
        0.1,
        10.0,
    );

    // Mutable Random Number Generator
    let mut rng = PCG32::new();
    let max_depth = 50;

    let world = random_scene(&mut rng);

    for j in (0..config.im_height).rev() {
        let processed =
            (((config.im_height - j) as Float / config.im_height as Float) * 100.0) as UInt;
        eprint!("\rRendering... {} %", processed);

        for i in 0..config.im_width {
            let mut pixel_color = Color3f::zeros();

            let (i, j) = (i as Float, j as Float);
            let (im_width, im_height) = (config.im_width as Float, config.im_height as Float);
            (0..config.spp).for_each(|_| {
                let (s, t) = (
                    (i + rng.next::<Float>()) / (im_width - 1.0),
                    (j + rng.next::<Float>()) / (im_height - 1.0),
                );

                let ray = camera.get_ray(s, t, rng.next());
                pixel_color = pixel_color + trace_ray(ray, &world, max_depth, &mut rng);
            });

            write_pixel(&mut buf, pixel_color, config.spp)
                .expect("An error occured while writting to the file");
        }
    }
    eprintln!("\nDone!");
}

pub struct RenderConfiguration {
    pub im_width: UInt,
    pub im_height: UInt,
    pub ratio: Float,
    pub spp: UInt,
    pub max_depth: UInt,
    pub output_filename: String,
}

impl RenderConfiguration {
    pub fn new(
        im_width: UInt,
        im_height: UInt,
        spp: UInt,
        max_depth: UInt,
        output_filename: String,
    ) -> RenderConfiguration {
        RenderConfiguration {
            im_width,
            im_height,
            ratio: im_width as Float / im_height as Float,
            spp,
            max_depth,
            output_filename,
        }
    }
}
