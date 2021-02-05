use crate::base::{vector::*, Float, UInt};
use exr::prelude::*;
use std::{ffi::OsStr, fmt::Debug, fs::File, io::BufReader, path::PathBuf};

#[derive(Clone)]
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
    pub fn from_file(filename: &PathBuf) -> Bitmap {
        let bitmap = if filename
            .extension()
            .map(|ext| ext == "exr")
            .unwrap_or(false)
        {
            Bitmap::load_exr(&filename)
        } else if filename
            .extension()
            .map(|ext| ext == "png" || ext == "tiff" || ext == "gif" || ext == "jpg")
            .unwrap_or(false)
        {
            Bitmap::load_png_gif_jpg_tiff(&filename)
        } else {
            panic!("Unsupported image file format!");
        };

        info!("Successfully loaded bitmap: {:?}", bitmap);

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

    pub fn write(&self, filename: &PathBuf) {
        let mut filename = filename.clone();
        if filename.extension().and_then(OsStr::to_str) == Some("exr") {
            self.write_exr(&filename);
        } else if filename
            .extension()
            .map(|ext| ext == "png" || ext == "tiff" || ext == "gif" || ext == "jpg")
            .unwrap_or(false)
        {
            self.write_png_gif_jpg_tiff(&filename);
        } else {
            warn!("Did not found any compatible image format, falling back to .exr");
            filename.set_extension("exr");
            self.write_exr(&filename);
        }
    }

    /// Loads png, gif, jpg and tiff files from disk and stores them in an internal Bitmap structure
    fn load_png_gif_jpg_tiff(filename: &PathBuf) -> Bitmap {
        let file = File::open(filename).expect("Problem opening the image file");

        let extension = filename.extension().and_then(OsStr::to_str);

        let image_format = if extension == Some("png") {
            image::ImageFormat::Png
        } else if extension == Some("tiff") {
            image::ImageFormat::Tiff
        } else if extension == Some("gif") {
            image::ImageFormat::Gif
        } else if extension == Some("jpg") || extension == Some("jpeg") {
            image::ImageFormat::Jpeg
        } else {
            panic!("Unsupported image file format!");
        };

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
        let image = image.into_rgb8();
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
        Bitmap {
            data,
            resolution,
            pixel_format: String::from("rgb"),
        }
    }

    /// Writes png, gif, jpg and tiff files to the disk
    fn write_png_gif_jpg_tiff(&self, filename: &PathBuf) {
        // We make sure to invert the y axis to write the image correctly
        let buffer: Vec<u8> = self
            .data
            .iter()
            .flat_map::<Vec<Float>, _>(|&linear_color| {
                (linear_to_srgb(linear_color) * 255.0)
                    .iter()
                    .cloned()
                    .collect()
            })
            .map(|value| value as u8)
            .collect();

        image::save_buffer(
            filename,
            &buffer[..],
            self.resolution.x as u32,
            self.resolution.y as u32,
            image::ColorType::Rgb8,
        )
        .unwrap()
    }

    /// Loads openexr format from the specified filename
    fn load_exr(filename: &PathBuf) -> Bitmap {
        todo!()
    }

    /// Writes openexr format to the specified filename
    fn write_exr(&self, filename: &PathBuf) {
        let mut r_data = Vec::with_capacity(self.data.len());
        let mut g_data = Vec::with_capacity(self.data.len());
        let mut b_data = Vec::with_capacity(self.data.len());
        for pixel in &self.data {
            r_data.push(pixel.x as f32);
            g_data.push(pixel.y as f32);
            b_data.push(pixel.z as f32);
        }

        let r = AnyChannel::new("R", FlatSamples::F32(r_data));
        let g = AnyChannel::new("G", FlatSamples::F32(g_data));
        let b = AnyChannel::new("B", FlatSamples::F32(b_data));

        if self.pixel_format != "rgb" {
            panic!("Unsupported pixel_format {}", self.pixel_format);
        }

        let mut layer = Layer::new(
            (self.resolution.x as usize, self.resolution.y as usize),
            LayerAttributes::named("final"),
            Encoding::FAST_LOSSLESS,
            AnyChannels::sorted(smallvec![r, g, b]),
        );

        layer.attributes.owner = Some(Text::from("Philippe Weier"));
        layer.attributes.comments = Some(Text::from("Rendered in Taranaki"));

        Image::from_single_layer(layer)
            .write()
            .to_file(filename)
            .unwrap();
    }
}

impl Debug for Bitmap {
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
        // Return uncorrected gamma
        if u <= 0.04045 {
            u / 12.92
        } else {
            ((u + 0.055) / 1.055).powf(2.4)
        }
    };
    srbg_color.map(inv_gamma_function)
}

#[test]
fn conversion_srgb_linear() {
    use approx::abs_diff_eq;

    let srgb_color = Color3f::new(0.2, 0.5, 0.2);

    assert!(abs_diff_eq!(
        srgb_color,
        linear_to_srgb(srgb_to_linear(srgb_color))
    ))
}
