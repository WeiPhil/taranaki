use super::color;
use crate::base::{vector::*, Float};
use exr::prelude as exrs;
use exr::prelude::*;
use image::codecs::hdr;
use serde::{de, Deserialize, Deserializer, Serialize};
use std::{
    ffi::OsStr,
    fmt::Debug,
    fs::File,
    io::{BufReader, BufWriter},
    path::Path,
};

#[derive(Clone, Debug, Copy, PartialEq)]
pub enum PixelFormat {
    Rgb,
    Rgba,
    Xyz,
    Xyza,
    Luminance, // 3 channels with the same brightness value
}

#[derive(Clone, Debug, Copy, Serialize, PartialEq)]
pub enum ImageSourceType {
    Auto,
    SRgb,
    Linear,
}

#[derive(Clone)]
pub struct Bitmap {
    data: Vec<Color3f>,   // pixel color data
    resolution: Vector2s, // (x,y)
    pixel_format: PixelFormat,
}

impl Bitmap {
    /// Create a new Bitmap from raw data with given resolution
    pub fn new(data: Vec<Color3f>, resolution: Vector2s) -> Bitmap {
        Bitmap {
            data,
            resolution,
            pixel_format: PixelFormat::Rgb,
        }
    }

    /// Create a new grayscale Bitmap from raw data with given resolution
    pub fn new_grayscale(data: Vec<Float>, resolution: Vector2s) -> Bitmap {
        let data = data.iter().map(|&value| Color3f::repeat(value)).collect();

        Bitmap {
            data,
            resolution,
            pixel_format: PixelFormat::Luminance,
        }
    }

    /// Create a bitmap from an image file
    pub fn from_file(filename: &Path, source: ImageSourceType) -> Bitmap {
        let bitmap = if filename
            .extension()
            .map(|ext| ext == "exr")
            .unwrap_or(false)
        {
            Bitmap::load_exr(&filename, source)
        } else if filename.extension().and_then(OsStr::to_str) == Some("hdr") {
            Bitmap::load_hdr(&filename, source)
        } else if filename
            .extension()
            .map(|ext| {
                ext == "png" || ext == "tiff" || ext == "gif" || ext == "jpg" || ext == "hdr"
            })
            .unwrap_or(false)
        {
            Bitmap::load_png_gif_jpg_tiff(&filename, source)
        } else {
            panic!("Unsupported image file format {:#?}!", filename.extension());
        };

        info!("Successfully loaded bitmap: {:?}", bitmap);

        bitmap
    }

    pub fn format(&self) -> PixelFormat {
        self.pixel_format
    }

    pub fn width(&self) -> usize {
        self.resolution.x
    }

    pub fn height(&self) -> usize {
        self.resolution.y
    }

    pub fn resolution(&self) -> &Vector2s {
        &self.resolution
    }

    pub fn data(&self) -> &Vec<Color3f> {
        &self.data
    }

    pub fn at(&self, x: usize, y: usize) -> &Color3f {
        &self.data[self.resolution.x * y + x]
    }

    pub fn compute_mean(&self) -> Color3f {
        let mut mean = Color3f::zeros();
        for rgb in &self.data {
            mean += rgb;
        }
        (1.0 / self.data.len() as Float) * mean
    }

    pub fn write(&self, filename: &Path) {
        let mut filename = filename.to_path_buf();
        if filename.extension().and_then(OsStr::to_str) == Some("exr") {
            self.write_exr(&filename);
        } else if filename.extension().and_then(OsStr::to_str) == Some("hdr") {
            self.write_hdr(&filename);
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
    fn load_png_gif_jpg_tiff(filename: &Path, source: ImageSourceType) -> Bitmap {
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
        } else if extension == Some("hdr") {
            image::ImageFormat::Hdr
        } else {
            panic!("Unsupported image file format {:#?}!", extension);
        };

        let buf = BufReader::new(file);
        let image = image::load(buf, image_format).unwrap();

        let normalization = 1.0 / 255.0;
        let image = image.into_rgb8();
        let resolution = Vector2s::new(image.width() as usize, image.height() as usize);
        let raw_data = image.into_raw();
        let data = raw_data
            .chunks_exact(3)
            .map(|rgb| {
                // we just assume srgb profile images which is a good approximation in most case
                // the best is still to use exrs or hdrs!
                match source {
                    ImageSourceType::Linear => {
                        Color3f::new(rgb[0] as Float, rgb[1] as Float, rgb[2] as Float)
                            * normalization
                    }
                    _ => color::srgb_to_linear(
                        Color3f::new(rgb[0] as Float, rgb[1] as Float, rgb[2] as Float)
                            * normalization,
                    ),
                }
            })
            .collect();
        Bitmap {
            data,
            resolution,
            pixel_format: PixelFormat::Rgb,
        }
    }

    /// Writes png, gif, jpg and tiff files to the disk
    fn write_png_gif_jpg_tiff(&self, filename: &Path) {
        if self.pixel_format != PixelFormat::Rgb && self.pixel_format != PixelFormat::Luminance {
            panic!("Unsupported pixel_format {:?}", self.pixel_format);
        }

        // We make sure to invert the y axis to write the image correctly
        let buffer: Vec<u8> = self
            .data
            .iter()
            .flat_map::<Vec<Float>, _>(|&linear_color| {
                (color::linear_to_srgb(linear_color) * 255.0)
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

    /// Loads an openexr image from the specified filename on disk
    fn load_exr(filename: &Path, source: ImageSourceType) -> Bitmap {
        let image = exrs::read_first_rgba_layer_from_file(
            filename,
            |resolution, _channels: &RgbaChannels| {
                let empty_line = vec![Color3f::zeros(); resolution.width()];
                vec![empty_line; resolution.height()]
            },
            move |pixel_vector: &mut Vec<Vec<Color3f>>,
                  position,
                  (r, g, b, _a): (f32, f32, f32, f32)| {
                pixel_vector[position.y()][position.x()] = match source {
                    ImageSourceType::SRgb => {
                        color::srgb_to_linear(Color3f::new(r as Float, g as Float, b as Float))
                    }
                    _ => Color3f::new(r as Float, g as Float, b as Float),
                }
            },
        )
        .unwrap();
        let data_2d = image.layer_data.channel_data.pixels;
        let resolution = Vector2s::new(data_2d[0].len(), data_2d.len());

        let data = data_2d.into_iter().flatten().collect::<Vec<Color3f>>();
        Bitmap {
            data,
            resolution,
            pixel_format: PixelFormat::Rgb,
        }
    }

    /// Writes an openexr image to the specified filename on disk
    fn write_exr(&self, filename: &Path) {
        if self.pixel_format != PixelFormat::Rgb && self.pixel_format != PixelFormat::Luminance {
            panic!("Unsupported pixel_format {:?}", self.pixel_format);
        }

        let lookup_pixels = |position: Vec2<usize>| -> (f32, f32, f32) {
            let pixel = self.at(position.x(), position.y());
            (pixel[0] as f32, pixel[1] as f32, pixel[2] as f32)
        };

        let mut layer = exrs::Layer::new(
            (self.resolution.x, self.resolution.y),
            exrs::LayerAttributes::named("final"),
            exrs::Encoding::FAST_LOSSLESS,
            SpecificChannels::rgb(lookup_pixels),
        );

        layer.attributes.owner = Some(exrs::Text::from("Philippe Weier"));
        layer.attributes.comments = Some(exrs::Text::from("Rendered in Taranaki"));

        exrs::Image::from_layer(layer)
            .write()
            .to_file(filename)
            .unwrap();
    }

    /// Loads an hdr image from the specified filename on disk
    fn load_hdr(filename: &Path, source: ImageSourceType) -> Bitmap {
        let file = File::open(filename).unwrap();
        let reader = BufReader::new(file);

        let hdr_decoder = hdr::HdrDecoder::new(reader).unwrap();
        let resolution = Vector2s::new(
            hdr_decoder.metadata().width as usize,
            hdr_decoder.metadata().height as usize,
        );

        let mut data = Vec::with_capacity(resolution.x * resolution.y);
        for rgb in hdr_decoder.read_image_hdr().unwrap().into_iter() {
            data.push(match source {
                ImageSourceType::SRgb => color::srgb_to_linear(Color3f::new(
                    rgb[0] as Float,
                    rgb[1] as Float,
                    rgb[2] as Float,
                )),
                _ => Color3f::new(rgb[0] as Float, rgb[1] as Float, rgb[2] as Float),
            });
        }
        Bitmap {
            data,
            resolution,
            pixel_format: PixelFormat::Rgb,
        }
    }

    /// Writes an hdr image from the specified filename on disk
    fn write_hdr(&self, filename: &Path) {
        if self.pixel_format != PixelFormat::Rgb && self.pixel_format != PixelFormat::Luminance {
            panic!("Unsupported pixel_format {:?}", self.pixel_format);
        }

        let buffer = BufWriter::new(File::create(&filename).unwrap());
        let hdr_encoder = hdr::HdrEncoder::new(buffer);
        let mut data = Vec::with_capacity(self.resolution.x * self.resolution.y);

        for rgb in &self.data {
            data.push(image::Rgb {
                0: [rgb[0] as f32, rgb[1] as f32, rgb[2] as f32],
            });
        }
        hdr_encoder
            .encode(
                &data,
                self.resolution.x as usize,
                self.resolution.y as usize,
            )
            .expect("Error while writing hdr image");
    }
}

impl Debug for Bitmap {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(fmt, "Bitmap [ resolution = {:?} ]", self.resolution,)
    }
}

/// Helper to safely parse the source type of an image
pub fn from_image_source_type<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<ImageSourceType, D::Error> {
    match toml::Value::deserialize(deserializer)? {
        toml::Value::String(value) => match value.as_ref() {
            "linear" => Ok(ImageSourceType::Linear),
            "srgb" => Ok(ImageSourceType::SRgb),
            "auto" => Ok(ImageSourceType::Auto),
            _ => Err(de::Error::custom(
                "source : expected one of 'linear', 'srgb' or 'auto'",
            )),
        },
        _ => Err(de::Error::custom(
            "source : expected one of 'linear', 'srgb' or 'auto'",
        )),
    }
}

#[test]
fn bitmap_at_pos() {
    use std::path::PathBuf;
    // relative from root/core/
    let filename = PathBuf::from("../data/tests/color_5x7.exr");

    let bitmap = Bitmap::from_file(&filename, ImageSourceType::Auto);

    assert_eq!(*bitmap.at(0, 0), Color3f::new(1.0, 0.0, 0.0));
    assert_eq!(*bitmap.at(1, 0), Color3f::new(0.0, 0.0, 0.0));
    assert_eq!(*bitmap.at(2, 0), Color3f::new(0.0, 1.0, 0.0));
    assert_eq!(*bitmap.at(3, 0), Color3f::new(0.0, 1.0, 1.0));
    assert_eq!(*bitmap.at(4, 0), Color3f::new(0.0, 0.0, 0.0));
    assert_eq!(*bitmap.at(0, 1), Color3f::new(1.0, 1.0, 1.0));
    assert_eq!(*bitmap.at(1, 1), Color3f::new(1.0, 0.0, 1.0));
    assert_eq!(*bitmap.at(2, 1), Color3f::new(0.0, 1.0, 1.0));
    assert_eq!(*bitmap.at(3, 1), Color3f::new(1.0, 1.0, 1.0));
    assert_eq!(*bitmap.at(4, 1), Color3f::new(1.0, 0.0, 1.0));
}

#[test]
fn read_write() {
    use std::path::PathBuf;
    // Reading a file and writing a file should result in the same image

    // let file_ext = "exr";
    let file = "lilienstein_1k";
    let file_ext = "hdr";

    // relative from root/core/
    let filename = PathBuf::from(format!("../data/tests/{}.{}", file, file_ext));

    let bitmap = Bitmap::from_file(&filename, ImageSourceType::Auto);

    Bitmap::new(bitmap.data, bitmap.resolution).write(&PathBuf::from(format!(
        "../data/tests/tmp/{}_written.{}",
        file, file_ext
    )));

    let file = "neurathen_rock_castle_2k";
    let file_ext = "exr";

    // relative from root/core/
    let filename = PathBuf::from(format!("../data/tests/{}.{}", file, file_ext));

    let bitmap = Bitmap::from_file(&filename, ImageSourceType::Auto);
    Bitmap::new(bitmap.data, bitmap.resolution).write(&PathBuf::from(format!(
        "../data/tests/tmp/{}_written.{}",
        file, file_ext
    )));
}
