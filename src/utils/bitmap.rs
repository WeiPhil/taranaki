use crate::utils::{vector::*, Float, UInt};
use exr::prelude::simple_image::*;
use std::{
    fmt::Display,
    fs::File,
    io::{BufReader, BufWriter, Write},
};

#[derive(Debug, Clone)]
pub struct Bitmap {
    data: Vec<Color3f>,   // pixel color data
    resolution: Vector2u, //(x,y)
    pixel_format: String,
}

impl Bitmap {
    /// Create a new Bitmap from raw data with given resolution
    pub fn new(data: Vec<Color3f>, resolution: Vector2u) -> Bitmap {
        Bitmap {
            data,
            resolution,
            pixel_format: String::from("rgb"),
        }
    }

    /// Create a bitmap from an image file
    pub fn from_file(filename: &str) -> Bitmap {
        let file = File::open(filename).expect("Problem opening the image file");
        // Using a BufWriter is ESSENTIAL, else a lock is taken at each write reducing speed a lot

        let image_format;

        if filename.ends_with(".png") {
            image_format = image::ImageFormat::Png;
        } else if filename.ends_with(".exr") {
            todo!("exr image support");
        } else if filename.ends_with(".tiff") {
            image_format = image::ImageFormat::Tiff;
        } else if filename.ends_with(".gif") {
            image_format = image::ImageFormat::Gif;
        } else if filename.ends_with(".jpg") {
            image_format = image::ImageFormat::Jpeg;
        } else {
            panic!("Unsupported file format for Bitmap!");
        }

        let buf = BufReader::new(file);
        let image = image::load(buf, image_format).unwrap();

        let max_value_norm;
        match image.color() {
            image::ColorType::Rgb8
            | image::ColorType::L8
            | image::ColorType::Rgba8
            | image::ColorType::La8 => max_value_norm = 1.0 / 255.0,
            image::ColorType::Rgb16
            | image::ColorType::L16
            | image::ColorType::Rgba16
            | image::ColorType::La16 => max_value_norm = 1.0 / 65535.0,
            _ => {
                panic!("Unsuported format");
            }
        }
        let image = image.into_rgb();
        let resolution = Vector2u::new(image.width() as UInt, image.height() as UInt);
        let raw_data = image.into_raw();
        let data = raw_data
            .chunks_exact(3)
            .map(|rgb| {
                // we just assume srgb profile images which is a good approximation in most case
                // the best is still to use exrs!
                srgb_to_linear(
                    Color3f::new(rgb[0] as Float, rgb[1] as Float, rgb[2] as Float)
                        * max_value_norm,
                )
            })
            .collect();
        let bitmap = Bitmap {
            data,
            resolution,
            pixel_format: String::from("rgb"),
        };

        info!("Successfully loaded bitmap: {}", bitmap);

        bitmap
    }

    pub fn width(&self) -> UInt {
        self.resolution.x
    }

    pub fn height(&self) -> UInt {
        self.resolution.y
    }

    pub fn resolution(&self) -> &Vector2u {
        &self.resolution
    }

    pub fn at(&self, pos: Point2u) -> Color3f {
        self.data[(self.resolution.x * pos.y + pos.x) as usize]
    }

    pub fn write(&self, filename: &str, spp: UInt) {
        if filename.ends_with(".exr") {
            self.write_exr(filename, spp);
        } else if filename.ends_with(".png") {
            self.write_png_gif_jpg_tiff(filename, spp);
        } else if filename.ends_with(".tiff") {
            self.write_png_gif_jpg_tiff(filename, spp);
        } else if filename.ends_with(".gif") {
            self.write_png_gif_jpg_tiff(filename, spp);
        } else if filename.ends_with(".jpg") {
            self.write_png_gif_jpg_tiff(filename, spp);
        } else if filename.ends_with(".ppm") {
            self.write_exr(filename, spp);
        } else {
            warn!("Did not found any compatible image format, falling back to .exr");
            self.write_ppm(filename, spp);
        }
    }

    fn write_png_gif_jpg_tiff(&self, filename: &str, spp: UInt) {
        let weight = 1.0 / spp as Float;
        let buffer: Vec<u8> = self
            .data
            .iter()
            .flat_map::<Vec<Float>, _>(|&linear_color| {
                (linear_to_srgb(linear_color * weight) * 255.0)
                    .iter()
                    .cloned()
                    .collect()
            })
            .map(|value| value as u8)
            .collect();

        // Nice for debuging pixel just add the pixels here
        if !cfg!(feature = "pixel_debug") {
            image::save_buffer(
                filename,
                &buffer[..],
                self.resolution.x as u32,
                self.resolution.y as u32,
                image::ColorType::Rgb8,
            )
            .unwrap()
        } else {
            image::save_buffer(filename, &buffer[..], 1, 1, image::ColorType::Rgb8).unwrap()
        }
    }

    fn write_ppm(&self, filename: &str, spp: UInt) {
        let file = File::create(filename).expect("Problem creating the file");
        // Using a BufWriter is ESSENTIAL, else a lock is taken at each write reducing speed a lot
        let mut buf = BufWriter::new(file);

        buf.write_all(format!("P3\n{} {}\n255\n", self.resolution.x, self.resolution.y).as_bytes())
            .unwrap();

        for color in &self.data {
            let weight = 1.0 / spp as Float;
            let mut pixel_color = weight * color;

            pixel_color = 255.0 * linear_to_srgb(pixel_color);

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

        let layer;

        // Nice for debuging pixel just add the pixels here
        if !cfg!(feature = "pixel_debug") {
            layer = Layer::new(
                "test-image".try_into().unwrap(),
                (self.resolution.x as usize, self.resolution.y as usize),
                smallvec![r, g, b],
            );
        } else {
            layer = Layer::new("test-image".try_into().unwrap(), (1, 1), smallvec![r, g, b]);
        }

        // lossless Run-length enconding of the exrs
        let mut layer = layer
            .with_compression(Compression::RLE)
            .with_block_format(None, attribute::LineOrder::Increasing);

        layer.attributes.owner = Some("Philippe Weier".try_into().unwrap());
        layer.attributes.comments = Some("Rendered in taranaki".try_into().unwrap());

        Image::new_from_single_layer(layer)
            .write_to_file(filename, write_options::high())
            .unwrap();
    }
}

impl Display for Bitmap {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(
            fmt,
            "Bitmap [ resolution = {:?} ]",
            self.resolution.as_slice(),
        )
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
