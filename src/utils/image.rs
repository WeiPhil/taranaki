use crate::utils::{vector::*, Float, UInt};
use std::{
    fs::File,
    io::{BufWriter, Write},
};

pub struct Image {
    data: Vec<Color3f>,   // pixel color data
    resolution: Vector2u, //(x,y)
    pixel_format: String,
}

impl Image {
    pub fn new(data: Vec<Color3f>, resolution: Vector2u) -> Image {
        Image {
            data,
            resolution,
            pixel_format: String::from("rgb"),
        }
    }

    pub fn write(&self, filename: &str, spp: UInt) {
        if filename.ends_with(".exr") {
            println!("Writting exr image...");
            self.write_exr(filename, spp);
        } else if filename.ends_with(".ppm") {
            println!("Writting ppm image...");
            self.write_exr(filename, spp);
        } else {
            println!("Writting exr image... ");
            println!("Did not found any compatible image format, falling back to .exr");
            self.write_ppm(filename, spp);
        }

        println!("Done!")
    }

    fn write_ppm(&self, filename: &str, spp: UInt) {
        let file = File::create(filename).expect("Problem creating the file");
        // Using a BufWriter is ESSENTIAL, else a lock is taken at each write reducing speed a lot
        let mut buf = BufWriter::new(file);

        buf.write_all(format!("P3\n{} {}\n255\n", self.resolution.x, self.resolution.y).as_bytes())
            .unwrap();

        for color in &self.data {
            let scale = 1.0 / spp as Float;
            let mut pixel_color = scale * color;

            pixel_color = 256.0 * linear_to_srgb(pixel_color);

            buf.write_all(
                format!(
                    "{} {} {}\n",
                    pixel_color[0] as UInt, pixel_color[1] as UInt, pixel_color[2] as UInt
                )
                .as_bytes(),
            )
            .unwrap();
        }
    }

    /// Writes openexr format to the specified filename
    fn write_exr(&self, filename: &str, spp: UInt) {
        use exr::prelude::simple_image::*;

        let weight = 1.0 / spp as Float;

        let mut r_data = Vec::with_capacity(self.data.len());
        let mut g_data = Vec::with_capacity(self.data.len());
        let mut b_data = Vec::with_capacity(self.data.len());
        for pixel in &self.data {
            let pixel = weight * pixel;
            r_data.push(pixel.x as f32);
            g_data.push(pixel.y as f32);
            b_data.push(pixel.z as f32);
        }

        let r = Channel::color_data("R".try_into().unwrap(), Samples::F32(r_data));
        let g = Channel::color_data("G".try_into().unwrap(), Samples::F32(g_data));
        let b = Channel::color_data("B".try_into().unwrap(), Samples::F32(b_data));

        if self.pixel_format != "rgb" {
            panic!("Unsupported pixel_format {}", self.pixel_format);
        }

        let layer = Layer::new(
            "test-image".try_into().unwrap(),
            (self.resolution.x as usize, self.resolution.y as usize),
            smallvec![r, g, b],
        );

        // lossless Run-length enconding of the exrs
        let mut layer = layer
            .with_compression(Compression::RLE)
            .with_block_format(None, attribute::LineOrder::Increasing);

        layer.attributes.owner = Some("Philippe Weier".try_into().unwrap());
        layer.attributes.comments = Some("Rendered in riowir".try_into().unwrap());

        Image::new_from_single_layer(layer)
            .write_to_file(filename, write_options::high())
            .unwrap();
    }
}

/// Converts an RGB color into srgb by applying the correct gamma correction and clamping
/// to any srgb color. See (https://en.wikipedia.org/wiki/SRGB)
fn linear_to_srgb(linear_color: Color3f) -> Color3f {
    let gamma_function = |u: Float| -> Float {
        let gamma_corrected = if u <= 0.0031308 {
            12.92 * u
        } else {
            1.055 * u.powf(1.0 / 2.4) - 0.055
        };
        na::clamp(gamma_corrected, 0.0, 1.0)
    };
    linear_color.map(gamma_function)
}

#[allow(unused)]
/// Converts an srgb color to linear applying inverse gamma correction.
/// See (https://en.wikipedia.org/wiki/SRGB)
fn srgb_to_linear(srbg_color: Color3f) -> Color3f {
    let inv_gamma_function = |u: Float| -> Float {
        let gamma_uncorrected = if u <= 0.04045 {
            u / 12.92
        } else {
            ((u + 0.055) / 1.055).powf(2.4)
        };
        gamma_uncorrected
    };
    srbg_color.map(inv_gamma_function)
}

#[test]
fn conversion_srgb_linear() {
    let srgb_color = Color3f::new(0.2, 0.5, 0.2);

    assert_eq!(srgb_color, linear_to_srgb(srgb_to_linear(srgb_color)))
}
