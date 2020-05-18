/// Extern crates used
extern crate nalgebra as na;
extern crate rand;
extern crate rand_pcg;

use rayon::prelude::*;

/// Main structure
pub mod core;
pub mod utils;

/// Render Process
use crate::core::{integrator::trace_ray, sensors::*};
use crate::utils::{
    image::write_pixel, random::PCG32, scenes::random_scene, vector::*, Float, UInt,
};

use std::{
    fs::File,
    io::{BufWriter, Write},
    marker::{Send, Sync},
};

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

pub fn render(config: RenderConfiguration, camera: impl Sensor + Sync + Send) {
    let file = File::create(config.output_filename).expect("Problem creating the file");
    // Using a BufWriter is ESSENTIAL, this speeds up the writting process to the file by 10 easilly
    let mut buf = BufWriter::new(file);

    buf.write_all(format!("P3\n{} {}\n255\n", config.im_width, config.im_height).as_bytes())
        .unwrap();

    // Mutable Random Number Generator
    let mut rng = PCG32::new();
    let max_depth = 50;

    let world = random_scene(&mut rng);

    let im_height = config.im_height as usize;
    let im_width = config.im_width as usize;

    // Calculate all the positions to allow an easy paralelization and or progressive rendering
    let mut positions: Vec<(Float, Float)> = Vec::with_capacity(im_height * im_width);
    for y in (0..config.im_height).rev() {
        for x in 0..config.im_width {
            positions.push((x as Float, y as Float));
        }
    }

    let (im_width, im_height) = (im_width as Float, im_height as Float);
    let spp = config.spp;

    eprintln!("Rendering... ");

    // scalar !
    // let pixels: Vec<Color3f> = positions
    //     .into_iter()
    //     .map(|(x, y)| {
    //         let (i, j) = (x as Float, y as Float);
    //         (0..spp)
    //             .map(|_| {
    //                 let (s, t) = (
    //                     (i + rng.next::<Float>()) / (im_width - 1.0),
    //                     (j + rng.next::<Float>()) / (im_height - 1.0),
    //                 );
    //                 let ray = camera.get_ray(s, t, rng.next());
    //                 trace_ray(ray, &world, max_depth, &mut rng)
    //             })
    //             .sum()
    //     })
    //     .collect();

    // parrallel !
    let pixels: Vec<Color3f> = positions
        .par_iter()
        .map(|(x, y)| {
            (0..spp)
                .map(|sample| {
                    let seed = x + im_width * (y + im_height * sample as Float);
                    let mut rng = PCG32::from(seed as UInt);

                    let (s, t) = (
                        (x + rng.next::<Float>()) / (im_width - 1.0),
                        (y + rng.next::<Float>()) / (im_height - 1.0),
                    );
                    let ray = camera.get_ray(s, t, rng.next());

                    trace_ray(ray, &world, max_depth, &mut rng)
                })
                .sum()
        })
        .collect();

    eprintln!("Done!");

    eprintln!("Writting to image... ");

    pixels.iter().for_each(|&pixel_color| {
        write_pixel(&mut buf, pixel_color, spp)
            .expect("An error occured while writting to the file")
    });

    eprintln!("Done!");
}
