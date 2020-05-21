use crate::utils::{vector::*, Float, UInt};
use std::{
    fs::File,
    io::{BufWriter, Error, Write},
};

fn write_color<W: Write>(
    buf: &mut BufWriter<W>,
    pixel_color: &Color3f,
    spp: UInt,
) -> Result<(), Error> {
    let scale = 1.0 / spp as Float;
    let mut pixel_color = scale * pixel_color;

    // Apply gamma correction of 2.2 as an approximation
    pixel_color
        .iter_mut()
        .for_each(|elem| *elem = na::clamp(elem.powf(1.0 / 2.2), 0.0, 0.999));

    pixel_color = 256.0 * pixel_color;

    buf.write_all(
        format!(
            "{} {} {}\n",
            pixel_color[0] as UInt, pixel_color[1] as UInt, pixel_color[2] as UInt
        )
        .as_bytes(),
    )
}

pub struct Image {
    // pixel color data
    data: Vec<Color3f>,
    // (x,y resolution)
    resolution: Vector2u,
}

impl Image {
    pub fn new(data: Vec<Color3f>, resolution: Vector2u) -> Image {
        Image { data, resolution }
    }

    pub fn write_image(&self, filename: &str, spp: UInt) -> Result<(), Error> {
        println!("Writting to image... ");

        let file = File::create(filename).expect("Problem creating the file");
        // Using a BufWriter is ESSENTIAL, this speeds up the writting process to the file by 10 easilly
        let mut buf = BufWriter::new(file);

        // Only ppm files for now
        buf.write_all(format!("P3\n{} {}\n255\n", self.resolution.x, self.resolution.y).as_bytes())
            .unwrap();

        for color in &self.data {
            write_color(&mut buf, color, spp)?;
        }
        println!("Done!");
        Ok(())
    }
}
