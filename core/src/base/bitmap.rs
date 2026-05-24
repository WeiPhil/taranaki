use crate::base::{
    color,
    configparsing::{Configurable, TnkiConfigId},
    filemanager::{FileManager, FileManagerError},
    spectrum::Spectrum,
    vector::*,
    Float, ScalarFloat,
};

use core::panic;
use exr::{
    image::{RgbaChannels, SpecificChannels},
    math::Vec2,
    prelude as exrs,
    prelude::WritableImage,
};

use std::{
    error::Error,
    ffi::OsStr,
    fmt::Debug,
    fs::File,
    io::{BufReader, BufWriter},
    path::Path,
};

#[cfg(feature = "spectral")]
use super::spectrum::SampledWavelengths;
#[cfg(feature = "spectral")]
use super::spectrum::SpectrumType;

#[derive(Clone, Debug, Copy, serde::Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DataFormat {
    /// The auto format usually converts image read from disk into linear rgb.
    /// Howevever, normal maps and bump maps will automatically use the Raw3 representation
    /// and thus not apply any gamma-compression/decompression when reading from disk.
    /// Interfaces can use the same logic
    Auto,
    /// Gamma-compressed sRGB values in [0,1]^3
    SRgb,
    /// Gamma-compressed sRGB values with alpha channel in [0,1]^4
    SRgba,
    /// Non-compressed (linear) sRgb
    Rgb,
    /// Non-compressed (linear) sRgb with alpha channel
    Rgba,
    /// XYZ tristimulus values (CIE 1931)
    Xyz,
    /// XYZ tristimulus values (CIE 1931) with alpha channel
    Xyza,
    /// Percieved brightness (luminance)
    Luminance,
    /// Raw data in packets of four with no associated color space
    Raw4,
    /// Raw data in packets of three with no associated color space
    Raw3,
    /// Raw data in packets of two with no associated color space
    Raw2,
    /// Raw data with no associated color space
    Raw,
    /// Special format that stores spectral data as a raw set of wavelength/values pairs.
    /// The data is internally stored contiguously, first the wavelenghts then their corresponding values.
    SpectrumSamples,
    /// Special format that stores rgb reflectance data
    /// If the spectral mode is used this will be uplifted when evaluated.
    ReflectanceRgb,
    /// Special format that stores rgb illuminant data (D65 based SPD)
    /// If the spectral mode is used this will be uplifted when evaluated.
    IlluminantRgb,
}

impl DataFormat {
    pub fn element_size(&self) -> usize {
        match self {
            DataFormat::Auto => panic!("DataFormat::Auto has no associated size!"),
            DataFormat::SRgb => 3,
            DataFormat::SRgba => 4,
            DataFormat::Rgb => 3,
            DataFormat::Rgba => 4,
            DataFormat::Xyz => 3,
            DataFormat::Xyza => 4,
            DataFormat::Luminance => 1,
            DataFormat::Raw4 => 4,
            DataFormat::Raw3 => 3,
            DataFormat::Raw2 => 2,
            DataFormat::Raw => 1,
            DataFormat::SpectrumSamples => {
                panic!("DataFormat::SpectrumSamples has not a size known at compilation!")
            }
            DataFormat::ReflectanceRgb => 3,
            DataFormat::IlluminantRgb => 3,
        }
    }
}

impl Default for DataFormat {
    fn default() -> Self {
        DataFormat::Auto
    }
}

impl Configurable for DataFormat {
    fn id(&self) -> TnkiConfigId {
        TnkiConfigId::invalid()
    }
}

#[derive(Clone)]
pub struct BitmapStorage {
    /// Raw floating point data stored in row-major order
    data: Vec<Float>,
    /// x and y resolution, respectively width and height of the underlying data
    resolution: Vector2s,
    /// The format in which the data is stored
    data_format: DataFormat,
    /// The number of floats represented by the underlying data
    element_size: usize,
}

impl BitmapStorage {
    /// Create a new bitmap from floating point data. The data is interpreted as a vector
    /// of consecutive values given by the pixel format and is expected in row-major order.
    /// For exemple a 2 by 3 image in DataFormat::Rgb would be given as the vector
    /// [r11,g11,b11,r12,g12,b12,r13,g13,b13,r21,g21,b21,...]
    /// No guarantee is made on the passed data correctness (e.g. gamma-compressed values between 0 and 1 or negative values)
    pub fn new(data: Vec<Float>, resolution: Vector2s, data_format: DataFormat) -> BitmapStorage {
        if data_format == DataFormat::Auto {
            panic!("Please specify an explicit DataFormat! Only bitmaps read from disk can use the DataFormat::Auto type")
        }
        BitmapStorage {
            data,
            resolution,
            data_format,
            element_size: data_format.element_size(),
        }
    }

    /// Create a new bitmap from a vector of spectrum with the given resolution and pixel format
    pub fn from_spectrum_samples(
        wavelengths: Vec<Float>,
        values: Vec<Float>,
        resolution: Vector2s,
    ) -> BitmapStorage {
        // TODO: For now only one SPD can be stored
        assert_eq!(resolution, Vector2s::repeat(1usize));
        let num_samples = wavelengths.len();
        assert_eq!(num_samples, values.len());
        let mut data = wavelengths;
        data.extend(values);
        BitmapStorage {
            data,
            resolution,
            data_format: DataFormat::SpectrumSamples,
            element_size: num_samples * 2,
        }
    }

    /// Create a new bitmap from a vector of rgb reflectance with the given resolution and pixel format
    pub fn from_reflectance_rgb(data: Vec<Color3f>, resolution: Vector2s) -> BitmapStorage {
        BitmapStorage {
            data: data.iter().flatten().cloned().collect(),
            resolution,
            data_format: DataFormat::ReflectanceRgb,
            element_size: DataFormat::ReflectanceRgb.element_size(),
        }
    }

    /// Create a new bitmap from a vector of rgb illuminant with the given resolution and pixel format
    pub fn from_illuminant_rgb(data: Vec<Color3f>, resolution: Vector2s) -> BitmapStorage {
        BitmapStorage {
            data: data.iter().flatten().cloned().collect(),
            resolution,
            data_format: DataFormat::IlluminantRgb,
            element_size: DataFormat::IlluminantRgb.element_size(),
        }
    }

    /// Create a new bitmap from a vector of three packed floats with the given resolution and pixel format
    /// No guarantee is made on the passed data correctness (e.g. gamma-compressed values between 0 and 1 or negative values)
    pub fn from_float3(
        data: Vec<Vector3f>,
        resolution: Vector2s,
        data_format: DataFormat,
    ) -> BitmapStorage {
        if data_format == DataFormat::Auto {
            panic!("Please specify an explicit DataFormat! Only bitmaps read from disk can use the DataFormat::Auto type")
        }
        assert!([
            DataFormat::SRgb,
            DataFormat::Rgb,
            DataFormat::Xyz,
            DataFormat::Raw3
        ]
        .contains(&data_format));

        BitmapStorage {
            data: data.iter().flatten().cloned().collect(),
            resolution,
            data_format,
            element_size: data_format.element_size(),
        }
    }

    /// Create a new bitmap from a vector of four packed floats with the given resolution and pixel format
    /// No guarantee is made on the passed data correctness (e.g. gamma-compressed values between 0 and 1 or negative values)
    pub fn from_float4(
        data: Vec<Vector4f>,
        resolution: Vector2s,
        data_format: DataFormat,
    ) -> BitmapStorage {
        if data_format == DataFormat::Auto {
            panic!("Please specify an explicit DataFormat! Only bitmaps read from disk can use the DataFormat::Auto type")
        }
        assert!([
            DataFormat::SRgba,
            DataFormat::Rgba,
            DataFormat::Xyza,
            DataFormat::Raw4
        ]
        .contains(&data_format));

        BitmapStorage {
            data: data.iter().flatten().cloned().collect(),
            resolution,
            data_format,
            element_size: data_format.element_size(),
        }
    }

    /// Create a new luminance bitmap with the given resolution
    /// No guarantee is made on the passed data correctness (e.g. negative values)
    pub fn from_luminance(data: Vec<Float>, resolution: Vector2s) -> BitmapStorage {
        BitmapStorage {
            data,
            resolution,
            data_format: DataFormat::Luminance,
            element_size: DataFormat::Luminance.element_size(),
        }
    }

    /// Create a bitmap from an image file and stores it in the given pixel format, the uncompress_gamma flag
    /// indicates wether ldr format should be automatically converted to linear colors if the format allows it
    /// or read as-is, this should usually be set to true.
    pub fn load_from_file(
        filename: &Path,
        data_format: DataFormat,
    ) -> Result<BitmapStorage, Box<dyn Error>> {
        // Check if file exists
        let filename = match FileManager::resolve(filename) {
            Err(FileManagerError::FilenameNotInPath(file)) => {
                return Err(
                    format!("The specified image doesn't exist on disk : {:?}", file).into(),
                )
            }
            Ok(file) => file,
        };

        let one_of_png_gif_jpg_tiff =
            |ext| ext == "png" || ext == "tiff" || ext == "gif" || ext == "jpg" || ext == "hdr";

        let bitmap = if filename
            .extension()
            .map(|ext| ext == "exr")
            .unwrap_or(false)
        {
            BitmapStorage::load_exr(filename, data_format)?
        } else if filename.extension().and_then(OsStr::to_str) == Some("hdr") {
            BitmapStorage::load_hdr(filename, data_format)?
        } else if filename
            .extension()
            .map(one_of_png_gif_jpg_tiff)
            .unwrap_or(false)
        {
            BitmapStorage::load_png_gif_jpg_tiff(filename, data_format)?
        } else {
            return Err(
                format!("Unsupported image file format {:#?}!", filename.extension()).into(),
            );
        };

        info!("Successfully loaded bitmap: {:?}", bitmap);

        Ok(bitmap)
    }

    /// Returns the underlying pixel format in which the data is stored
    pub fn format(&self) -> DataFormat {
        self.data_format
    }

    /// Returns the width of the bitmap
    pub fn width(&self) -> usize {
        self.resolution.x
    }

    /// Returns the height of the bitmap
    pub fn height(&self) -> usize {
        self.resolution.y
    }

    /// Returns the resolution of the bitmap
    pub fn resolution(&self) -> &Vector2s {
        &self.resolution
    }

    /// Returns a reference to the data stored
    pub fn data(&self) -> &[Float] {
        &self.data
    }

    /// Returns a slice from the underlying data at position (x,y)
    /// The size of the slice is directly determined by the underlying
    /// pixel format.
    pub fn data_at(&self, x: usize, y: usize) -> &[Float] {
        let offset = (self.resolution.x * y + x) * self.element_size;
        &self.data[offset..(offset + self.element_size)]
    }

    /// Returns the float at position (x,y). Note there is no extra check
    /// on the pixel format to match the output type to avoid extra runtime costs.
    /// It is the callers responsability to call this function accordingly.
    pub fn float_at(&self, x: usize, y: usize) -> Float {
        self.data[(self.resolution.x * y + x) * self.element_size]
    }

    /// Returns a Vector3f/Color3f at position (x,y). Note there is no extra check
    /// on the pixel format to match the output type to avoid extra runtime costs.
    /// It is the callers responsability to call this function accordingly.
    pub fn float3_at(&self, x: usize, y: usize) -> Vector3f {
        debug_assert!([
            DataFormat::SRgb,
            DataFormat::Rgb,
            DataFormat::ReflectanceRgb,
            DataFormat::IlluminantRgb,
            DataFormat::Xyz,
            DataFormat::Raw3
        ]
        .contains(&self.data_format));
        let offset = (self.resolution.x * y + x) * self.element_size;
        Vector3f::new(
            self.data[offset],
            self.data[offset + 1],
            self.data[offset + 2],
        )
    }

    /// Returns a Vector4f/Color4f at position (x,y). Note there is no extra check
    /// on the pixel format to match the output type to avoid extra runtime costs.
    /// It is the callers responsability to call this function accordingly.
    pub fn float4_at(&self, x: usize, y: usize) -> Vector4f {
        debug_assert!([
            DataFormat::SRgba,
            DataFormat::Rgba,
            DataFormat::Xyza,
            DataFormat::Raw4
        ]
        .contains(&self.data_format));
        let offset = (self.resolution.x * y + x) * self.element_size;
        Vector4f::new(
            self.data[offset],
            self.data[offset + 1],
            self.data[offset + 2],
            self.data[offset + 3],
        )
    }

    /// Returns a Spectrum at position (x,y). Note there is no extra check
    /// on the pixel format to match the output type to avoid extra runtime costs.
    /// It is the callers responsability to call this function accordingly.
    #[cfg(feature = "rgb")]
    pub fn spectrum_at(&self, x: usize, y: usize) -> Spectrum {
        let offset = (self.resolution.x * y + x) * self.element_size;
        Spectrum::from_rgb_slice(&self.data[offset..(offset + self.element_size)])
    }

    /// Returns a Spectrum at position (x,y) after applying uplifting if needed. Note there is no extra check
    /// on the pixel format to match the output type to avoid extra runtime costs.
    /// It is the callers responsability to call this function accordingly.
    #[cfg(feature = "spectral")]
    pub fn spectrum_at(&self, x: usize, y: usize, wavelengths: &SampledWavelengths) -> Spectrum {
        let offset = (self.resolution.x * y + x) * self.element_size;
        let rgb_slice = &self.data[offset..(offset + self.element_size)];
        match self.data_format {
            DataFormat::ReflectanceRgb => {
                Spectrum::from_rgb_slice(rgb_slice, wavelengths, SpectrumType::Reflectance)
            }
            DataFormat::IlluminantRgb => {
                Spectrum::from_rgb_slice(rgb_slice, wavelengths, SpectrumType::Illuminant)
            }
            _ => panic!("{:?} is not a spectrum!", self.data_format),
        }
    }

    fn convert_from_rgb_into(&mut self, data_format: DataFormat) {
        assert!([
            DataFormat::Rgb,
            DataFormat::Rgba,
            DataFormat::ReflectanceRgb,
            DataFormat::IlluminantRgb
        ]
        .contains(&self.data_format));

        match data_format {
            DataFormat::ReflectanceRgb | DataFormat::IlluminantRgb | DataFormat::Raw3 => (),
            DataFormat::SRgba => {
                self.data = self
                    .data
                    .chunks_exact(4)
                    .flat_map(|rgba| {
                        let srgb = color::linear_slice_to_srgb(&rgba[..3]);
                        srgb.push(rgba[3]).as_slice().to_vec()
                    })
                    .collect();
            }
            DataFormat::SRgb => {
                self.data = self
                    .data
                    .chunks_exact(3)
                    .flat_map(|rgb| color::linear_slice_to_srgb(rgb).as_slice().to_vec())
                    .collect();
            }
            DataFormat::Xyza => {
                self.data = self
                    .data
                    .chunks_exact(4)
                    .flat_map(|rgba| {
                        let srgb = color::rgb_slice_to_xyz(&rgba[..3]);
                        srgb.push(rgba[3]).as_slice().to_vec()
                    })
                    .collect();
            }
            DataFormat::Xyz => {
                self.data = self
                    .data
                    .chunks_exact(3)
                    .flat_map(|rgb| color::rgb_slice_to_xyz(rgb).as_slice().to_vec())
                    .collect();
            }
            _ => panic!("Converting from Rgb into {:?} is not allowed", data_format),
        }
        self.data_format = data_format;
    }

    fn convert_into_rgb(&mut self) {
        match self.data_format {
            DataFormat::ReflectanceRgb | DataFormat::IlluminantRgb | DataFormat::Raw3 => {
                self.data_format = DataFormat::Rgb;
            }
            DataFormat::SRgba => {
                self.data = self
                    .data
                    .chunks_exact(4)
                    .flat_map(|srgba| {
                        let srgb = color::srgb_slice_to_linear(&srgba[..3]);
                        srgb.push(srgba[3]).as_slice().to_vec()
                    })
                    .collect();
                self.data_format = DataFormat::Rgba;
            }
            DataFormat::SRgb => {
                self.data = self
                    .data
                    .chunks_exact(3)
                    .flat_map(|srgb| color::srgb_slice_to_linear(srgb).as_slice().to_vec())
                    .collect();
                self.data_format = DataFormat::Rgb;
            }
            DataFormat::Xyza => {
                self.data = self
                    .data
                    .chunks_exact(4)
                    .flat_map(|xyza| {
                        let xyz = color::xyz_slice_to_rgb(&xyza[..3]);
                        xyz.push(xyza[3]).as_slice().to_vec()
                    })
                    .collect();
                self.data_format = DataFormat::Rgba;
            }
            DataFormat::Xyz => {
                self.data = self
                    .data
                    .chunks_exact(3)
                    .flat_map(|xyz| color::xyz_slice_to_rgb(xyz).as_slice().to_vec())
                    .collect();
                self.data_format = DataFormat::Rgb;
            }
            _ => panic!(
                "Converting into Rgb/a from {:?} is not allowed",
                self.data_format
            ),
        }
    }

    /// Converts the current data to the specified format if the source and target format
    /// have the same element size. For Spectrum data, the conversion will first convert to rgb
    //  values and then in the desired format if possible.
    /// The conversion into Spectrum data is only possible in RGB mode, in spectral mode,
    /// an adequate spectral uplifting method needs to be used in place.   
    pub fn convert_into(&mut self, data_format: DataFormat) {
        if self.data_format != DataFormat::SpectrumSamples {
            assert_eq!(self.element_size, data_format.element_size());
        }
        match self.data_format {
            DataFormat::Raw | DataFormat::Raw3 | DataFormat::Raw4 => {
                debug!(
                    "Implicit bitmap conversion from {:?} into {:?}",
                    self.data_format, data_format
                );
                self.data_format = data_format;
            }
            DataFormat::Rgb
            | DataFormat::Rgba
            | DataFormat::ReflectanceRgb
            | DataFormat::IlluminantRgb => {
                debug!(
                    "Explicit bitmap conversion from {:?} into {:?}",
                    self.data_format, data_format
                );
                self.convert_from_rgb_into(data_format);
            }
            DataFormat::SpectrumSamples => {
                panic!("SpectrumSamples data type not supported yet")
                // debug!(
                //     "Explicit bitmap conversion from {:?} into Rgb",
                //     self.data_format
                // );
                // let half_size = self.element_size / 2;
                // self.data = self
                //     .data
                //     .chunks_exact(self.element_size)
                //     .flat_map(|spectrum_slice| {
                //         color::xyz_to_rgb(&wavelength_spectrum_to_xyz(
                //             &spectrum_slice[..half_size],
                //             &spectrum_slice[half_size..],
                //         ))
                //         .data
                //         .into_iter()
                //     })
                //     .collect();
                // self.data_format = DataFormat::Rgb;
                // self.element_size = 3;
                // self.convert_into(data_format);
            }
            _ => {
                debug!(
                    "Explicit bitmap conversion from {:?} into {:?}",
                    self.data_format, data_format
                );
                self.convert_into_rgb();
                if ![DataFormat::Rgb, DataFormat::Rgba].contains(&data_format) {
                    debug!(
                        "Explicit bitmap conversion from {:?} into {:?}",
                        self.data_format, data_format
                    );
                    self.convert_from_rgb_into(data_format);
                }
            }
        }
    }

    /// This conversion function works similarly to `convert_into` but will discard the
    /// specified channels. The channels index (starting from 0) must be present in the current format.
    /// E.g. suppose the source format is SRgba and the desired target format is Raw2
    /// with only the red and blue channel left, channels_idx would be &[1,3].
    pub fn convert_into_lossy(&mut self, _data_format: DataFormat, _channels_idx: &[usize]) {
        todo!()
    }

    /// This conversion function works similarly to `convert_into` but takes an additional
    /// argument to specify the missing channel data. The extra data must match the current resolution
    /// and assumes all the data of the first extra channel in the first index of the 2d slice in row-major
    /// order : extra_data[0] = [first_new_channel_data],..., extra_data[i] = [ith_new_channel_data]
    /// The `convert_after` boolean specifies wether the conversion to the new type should be applied before
    /// or after adding the extra channels.
    pub fn convert_into_with(
        &mut self,
        _data_format: DataFormat,
        _extra_channel_data: &[&[Float]],
        _convert_after: bool,
    ) {
        todo!()
    }

    /// Write the data to disk if the format is compliant with the extension of the filename.
    /// E.g. linear RGB values to exr or hdr format.
    /// If auto_convert is true it will try to convert to an appropriate type given the extension.
    /// E.g. linear RGB values written to a low dynamic range fileformat will be gamma-compressed.
    pub fn write(&mut self, filename: &Path, auto_convert: bool) {
        let mut filename = filename.to_path_buf();
        let extension_opt = filename.extension().and_then(OsStr::to_str);

        if [Some("png"), Some("tiff"), Some("gif"), Some("jpg")].contains(&extension_opt) {
            // Convert to LDR format if possible
            if auto_convert {
                match self.data_format {
                    DataFormat::Rgb
                    | DataFormat::Rgba
                    | DataFormat::SpectrumSamples
                    | DataFormat::ReflectanceRgb
                    | DataFormat::IlluminantRgb => self.convert_into(DataFormat::SRgb),
                    DataFormat::Luminance => {
                        let luminance_clone = self.data.clone();
                        self.convert_into_with(
                            DataFormat::Raw3,
                            &[&luminance_clone, &luminance_clone],
                            false,
                        )
                    }
                    DataFormat::SRgb | DataFormat::SRgba | DataFormat::Raw3 | DataFormat::Raw4 => {}
                    format => panic!(
                        "Can't auto convert format {:?} for {:?} image format!",
                        format,
                        extension_opt.unwrap()
                    ),
                }
            }
            // Write the LDR file
            self.write_png_gif_jpg_tiff(&filename);
        } else if [Some("exr"), Some("hdr"), None].contains(&extension_opt) {
            // Convert to HDR format if possible
            if auto_convert {
                match self.data_format {
                    DataFormat::SRgb => self.convert_into(DataFormat::Rgb),
                    DataFormat::SRgba => self.convert_into(DataFormat::Rgba),
                    DataFormat::SpectrumSamples => self.convert_into(DataFormat::Rgb),
                    DataFormat::Luminance => {
                        let luminance_clone = self.data.clone();
                        self.convert_into_with(
                            DataFormat::Raw3,
                            &[&luminance_clone, &luminance_clone],
                            false,
                        )
                    }
                    DataFormat::Rgb
                    | DataFormat::Rgba
                    | DataFormat::ReflectanceRgb
                    | DataFormat::IlluminantRgb
                    | DataFormat::Xyz
                    | DataFormat::Xyza
                    | DataFormat::Raw3
                    | DataFormat::Raw4 => (),
                    format => panic!(
                        "Can't auto convert format {:?} for {:?} image format!",
                        format,
                        extension_opt.unwrap()
                    ),
                }
            }
            // Write the HDR file
            if extension_opt == Some("hdr") {
                self.write_hdr(&filename);
            } else {
                if extension_opt.is_none() {
                    filename.set_extension("exr");
                    warn!("Did not found any compatible image format, falling back to .exr");
                }
                self.write_exr(&filename);
            }
        }
    }

    /// Loads png, gif, jpg and tiff files from disk. When the data format is set to Auto the read data
    /// is stored into linear RGB colors. For any of the RGB variant linear format we always uncompress the gamma-compressed data
    /// (assuming sRGB gamma-compressed image data). If this is not desired, you should use the raw format and convert the data.
    /// If an explicit format was specified the uncompress_gamma flag will  gamma-compressed data is not converted but the internal format
    /// is set to the one specified.
    /// Only Data formats of size three (or fours if an alpha channel is present) are valid
    /// data formats. If a conversion is needed, e.g. to luminance, the `convert` function should
    /// be used instead after the bitmap was created.
    fn load_png_gif_jpg_tiff<P: AsRef<Path>>(
        filename: P,
        mut data_format: DataFormat,
    ) -> Result<BitmapStorage, Box<dyn Error>> {
        if data_format == DataFormat::SpectrumSamples {
            return Err("Loading spectral data is not possible using a bitmap!".into());
        }
        let file = File::open(&filename).expect("Problem opening the image file");

        let extension = filename.as_ref().extension().and_then(OsStr::to_str);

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
            return Err(format!("Unsupported image file format {:?}!", extension).into());
        };

        let buf = BufReader::new(file);
        let image = image::ImageReader::with_format(buf, image_format).decode().unwrap();

        let normalization = 1.0 / 255.0;
        let image = image.into_rgba8();
        let resolution = Vector2s::new(image.width() as usize, image.height() as usize);
        let raw_data = image.into_raw();

        if let DataFormat::Auto = data_format {
            data_format = DataFormat::Rgb;
        }
        let uncompress_gamma = [
            DataFormat::Rgb,
            DataFormat::Rgba,
            DataFormat::ReflectanceRgb,
            DataFormat::IlluminantRgb,
        ]
        .contains(&data_format);

        let element_size = data_format.element_size();

        let data = raw_data
            .chunks_exact(4)
            .flat_map(|rgba| {
                // we just assume srgb profile images which is a good approximation in most case
                // the best is still to use exrs or hdrs!
                match element_size {
                    3 => {
                        if uncompress_gamma {
                            let linear_rgb = color::srgb_to_linear(
                                &(Color3f::new(
                                    rgba[0] as ScalarFloat,
                                    rgba[1] as ScalarFloat,
                                    rgba[2] as ScalarFloat,
                                ) * normalization),
                            );
                            vec![linear_rgb[0], linear_rgb[1], linear_rgb[2]].into_iter()
                        } else {
                            vec![
                                Float::from(rgba[0] as ScalarFloat * normalization),
                                Float::from(rgba[1] as ScalarFloat * normalization),
                                Float::from(rgba[2] as ScalarFloat * normalization),
                            ]
                            .into_iter()
                        }
                    }
                    4 => vec![
                        Float::from(rgba[0] as ScalarFloat * normalization),
                        Float::from(rgba[1] as ScalarFloat * normalization),
                        Float::from(rgba[2] as ScalarFloat * normalization),
                        Float::from(rgba[3] as ScalarFloat * normalization),
                    ]
                    .into_iter(),
                    _ => panic!("Unsupported data_format {:?}", data_format),
                }
            })
            .collect();

        Ok(BitmapStorage {
            data,
            resolution,
            data_format,
            element_size: data_format.element_size(),
        })
    }

    /// Writes png, gif, jpg and tiff files to the disk in sRgb
    fn write_png_gif_jpg_tiff(&self, filename: &Path) {
        let color_type = match self.element_size {
            3 => image::ExtendedColorType::Rgb8,
            4 => image::ExtendedColorType::Rgba8,
            _ => panic!("Can't write {:?} without conversion", self.data_format),
        };

        // As all the buffers are stored in floating point buffers we need to rescale them
        // to store them as u8.
        if let Err(image_error) = image::save_buffer(
            filename,
            &self
                .data
                .iter()
                .map(|value| {
                    if *value >= 1.0 {
                        255
                    } else {
                        ScalarFloat::from((*value * 256.0).floor()) as u8
                    }
                })
                .collect::<Vec<u8>>(),
            self.resolution.x as u32,
            self.resolution.y as u32,
            color_type,
        ) {
            error!(
                "Error while writting {} : {:?}",
                filename.display(),
                image_error
            );
        }
    }

    /// Loads an exr image from the disk. When the data format is set to Auto the read data
    /// is stored into linear RGB colors. If an explicit format was specified the data is
    /// simply read as a linear RGB color but sets the internal format to the one specified.
    /// Only Data formats of size three (or fours if an alpha channel is present) are valid
    /// data formats. If a conversion is needed, e.g. to luminance, the `convert` function should
    /// be used instead after the bitmap was created.
    fn load_exr<P: AsRef<Path>>(
        filename: P,
        mut data_format: DataFormat,
    ) -> Result<BitmapStorage, Box<dyn Error>> {
        if data_format == DataFormat::SpectrumSamples {
            return Err("Loading spectral data is not possible using a bitmap!".into());
        }
        if let DataFormat::Auto = data_format {
            data_format = DataFormat::Rgb;
        }
        let element_size = data_format.element_size();

        let image = exrs::read_first_rgba_layer_from_file(
            filename,
            move |resolution, channels: &RgbaChannels| {
                if element_size == 4 && channels.3.is_none() {
                    warn!(
                        "The exr doesn't contain any alpha channel, using a default value of 1.0"
                    );
                }
                (
                    vec![Float::from(0.0); resolution.0 * resolution.1 * element_size],
                    resolution,
                )
            },
            move |(pixel_vector, resolution): &mut (Vec<Float>, Vec2<usize>),
                  pos: Vec2<usize>,
                  (r, g, b, a): (f32, f32, f32, f32)| {
                let offset = (resolution.0 * pos.1 + pos.0) * element_size;
                match element_size {
                    3 => {
                        pixel_vector[offset] = Float::from(r as ScalarFloat);
                        pixel_vector[offset + 1] = Float::from(g as ScalarFloat);
                        pixel_vector[offset + 2] = Float::from(b as ScalarFloat);
                    }
                    4 => {
                        pixel_vector[offset] = Float::from(r as ScalarFloat);
                        pixel_vector[offset + 1] = Float::from(g as ScalarFloat);
                        pixel_vector[offset + 2] = Float::from(b as ScalarFloat);
                        pixel_vector[offset + 3] = Float::from(a as ScalarFloat);
                    }
                    _ => panic!("Unsupported data_format {:?}", data_format),
                }
            },
        )
        .expect("At least one rgb/a layer must be present in the file!");

        let (data, res) = image.layer_data.channel_data.pixels;
        let resolution = Vector2s::new(res.0, res.1);

        Ok(BitmapStorage {
            data,
            resolution,
            data_format,
            element_size: data_format.element_size(),
        })
    }

    /// Writes an openexr image to the specified filename on disk
    fn write_exr(&self, filename: &Path) {
        match self.element_size {
            3 => {
                let lookup_pixels = |position: Vec2<usize>| -> (f32, f32, f32) {
                    let pixel = self.float3_at(position.x(), position.y());
                    (
                        ScalarFloat::from(pixel[0]) as f32,
                        ScalarFloat::from(pixel[1]) as f32,
                        ScalarFloat::from(pixel[2]) as f32,
                    )
                };

                let mut layer = exrs::Layer::new(
                    (self.resolution.x, self.resolution.y),
                    exrs::LayerAttributes::default(),
                    exrs::Encoding::FAST_LOSSLESS,
                    SpecificChannels::rgb(lookup_pixels),
                );

                layer.attributes.owner = Some(exrs::Text::from("Philippe Weier"));
                layer.attributes.comments = Some(exrs::Text::from("Rendered with Taranaki"));

                exrs::Image::from_layer(layer)
                    .write()
                    .to_file(filename)
                    .unwrap();
            }
            4 => {
                let lookup_pixels = |position: Vec2<usize>| -> (f32, f32, f32, f32) {
                    let pixel = self.float4_at(position.x(), position.y());
                    (
                        ScalarFloat::from(pixel[0]) as f32,
                        ScalarFloat::from(pixel[1]) as f32,
                        ScalarFloat::from(pixel[2]) as f32,
                        ScalarFloat::from(pixel[3]) as f32,
                    )
                };

                let mut layer = exrs::Layer::new(
                    (self.resolution.x, self.resolution.y),
                    exrs::LayerAttributes::default(),
                    exrs::Encoding::FAST_LOSSLESS,
                    SpecificChannels::rgba(lookup_pixels),
                );

                layer.attributes.owner = Some(exrs::Text::from("Philippe Weier"));
                layer.attributes.comments = Some(exrs::Text::from("Rendered with Taranaki"));

                exrs::Image::from_layer(layer)
                    .write()
                    .to_file(filename)
                    .unwrap();
            }
            _ => panic!("Can't write {:?} without conversion", self.data_format),
        }
    }

    /// Loads an hdr image from the disk. When the data format is set to Auto the read data
    /// is stored into linear RGB colors. If an explicit format was specified the data is
    /// simply read as a linear RGB color but sets the internal format to the one specified.
    /// Only Data formats of size three (or fours if an alpha channel is present) are valid
    /// data formats, however alpha channels are not supported and simply set to 1.0.
    /// If a conversion is needed, e.g. to luminance, the `convert` function should
    /// be used instead after the bitmap was created.
    fn load_hdr<P: AsRef<Path>>(
        filename: P,
        mut data_format: DataFormat,
    ) -> Result<BitmapStorage, Box<dyn Error>> {
        if data_format == DataFormat::SpectrumSamples {
            return Err("Loading spectral data is not possible using a bitmap!".into());
        }
        if let DataFormat::Auto = data_format {
            data_format = DataFormat::Rgb;
        }

        let file = File::open(&filename).unwrap();
        let reader = BufReader::new(file);

        // In image 0.25+, we use ImageReader to decode and then convert to Rgb32F
        let image = image::ImageReader::with_format(reader, image::ImageFormat::Hdr)
            .decode()
            .unwrap();
        let hdr_image = image.into_rgb32f();
        let resolution = Vector2s::new(hdr_image.width() as usize, hdr_image.height() as usize);

        let element_size = data_format.element_size();
        let mut data = Vec::with_capacity(resolution.x * resolution.y * data_format.element_size());

        for pixel in hdr_image.pixels() {
            let rgb = pixel.0;
            match element_size {
                3 => data.extend_from_slice(&[
                    Float::from(rgb[0] as ScalarFloat),
                    Float::from(rgb[1] as ScalarFloat),
                    Float::from(rgb[2] as ScalarFloat),
                ]),
                4 => {
                    warn!("The hdr loader doesn't support alpha channels, using a default value of 1.0");
                    data.extend_from_slice(&[
                        Float::from(rgb[0] as ScalarFloat),
                        Float::from(rgb[1] as ScalarFloat),
                        Float::from(rgb[2] as ScalarFloat),
                        Float::from(1.0),
                    ])
                }
                _ => return Err(format!("Unsupported data_format {:?}", data_format).into()),
            }
        }

        Ok(BitmapStorage {
            data,
            resolution,
            data_format,
            element_size: data_format.element_size(),
        })
    }

    /// Writes an hdr image from the specified filename on disk
    fn write_hdr(&self, filename: &Path) {
        let buffer = BufWriter::new(File::create(&filename).unwrap());
        let hdr_encoder = image::codecs::hdr::HdrEncoder::new(buffer);

        // Build a flat f32 RGB buffer for the encoder
        let mut float_data: Vec<f32> = Vec::with_capacity(self.resolution.x * self.resolution.y * 3);
        match self.data_format.element_size() {
            3 => {
                self.data.chunks_exact(3).for_each(|rgb| {
                    float_data.push(ScalarFloat::from(rgb[0]) as f32);
                    float_data.push(ScalarFloat::from(rgb[1]) as f32);
                    float_data.push(ScalarFloat::from(rgb[2]) as f32);
                });
            }
            4 => {
                warn!("The fourth channel is ignored when writting hdr format files");
                self.data.chunks_exact(4).for_each(|rgba| {
                    float_data.push(ScalarFloat::from(rgba[0]) as f32);
                    float_data.push(ScalarFloat::from(rgba[1]) as f32);
                    float_data.push(ScalarFloat::from(rgba[2]) as f32);
                });
            }
            _ => panic!("Unsupported data_format {:?}", self.data_format),
        }

        // image 0.25: use write_image from the ImageEncoder trait
        use image::ImageEncoder;
        let byte_data: &[u8] = unsafe {
            std::slice::from_raw_parts(
                float_data.as_ptr() as *const u8,
                float_data.len() * std::mem::size_of::<f32>(),
            )
        };
        hdr_encoder
            .write_image(
                byte_data,
                self.resolution.x as u32,
                self.resolution.y as u32,
                image::ExtendedColorType::Rgb32F,
            )
            .expect("Error while writing hdr image");
    }
}

impl Debug for BitmapStorage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BitmapStorage")
            .field("resolution", &self.resolution)
            .field("data_format", &self.data_format)
            .field("data", &String::from("(omitted)"))
            .finish()
    }
}

/// Helper to safely parse the pixel type of an image
impl<'de> serde::Deserialize<'de> for DataFormat {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        match toml::Value::deserialize(deserializer)? {
                toml::Value::String(value) => match value.to_ascii_lowercase().as_ref() {
                    "auto" => Ok(DataFormat::Auto),
                    "rgb" => Ok(DataFormat::Rgb),
                    "rgba" => Ok(DataFormat::Rgba),
                    "xyz" => Ok(DataFormat::Xyz),
                    "xyza" => Ok(DataFormat::Xyza),
                    "luminance" => Ok(DataFormat::Luminance),
                    "raw4" => Ok(DataFormat::Raw4),
                    "raw3" => Ok(DataFormat::Raw3),
                    "raw2" => Ok(DataFormat::Raw2),
                    "raw" => Ok(DataFormat::Raw),
                    "wavelength_spectrum" => Ok(DataFormat::SpectrumSamples),
                    "reflectance_rgb" => Ok(DataFormat::ReflectanceRgb),
                    "illuminant_rgb" => Ok(DataFormat::IlluminantRgb),
                    _ => Err(serde::de::Error::custom(
                        "DataFormat : expected one of 'rgb', 'rgba', 'xyz', 'xyza', 'luminance', 
                        'raw4', 'raw3', 'raw2', 'raw', 'reflectance_rgb', 'illuminant_rgb' or 'wavelength_spectrum'",
                    )),
                },
                _ => Err(serde::de::Error::custom(
                    "DataFormat : expected one of 'rgb', 'rgba', 'xyz', 'xyza', 'luminance', 
                    'raw4', 'raw3', 'raw2', 'raw', 'reflectance_rgb', 'illuminant_rgb' or 'wavelength_spectrum'",
                )),
            }
    }
}

#[test]
fn bitmap_at_pos() {
    use std::path::PathBuf;
    // Reading a file and writing a file should result in the same image
    let mut filename = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    filename.push("tests/data/color_5x3.exr");

    let bitmap = BitmapStorage::load_from_file(&filename, DataFormat::Rgb).unwrap();

    assert_eq!(bitmap.float3_at(0, 0), Color3f::new(1.0, 0.0, 0.0));
    assert_eq!(bitmap.float3_at(1, 0), Color3f::new(0.0, 0.0, 0.0));
    assert_eq!(bitmap.float3_at(2, 0), Color3f::new(0.0, 1.0, 0.0));
    assert_eq!(bitmap.float3_at(3, 0), Color3f::new(0.0, 1.0, 1.0));
    assert_eq!(bitmap.float3_at(4, 0), Color3f::new(0.0, 0.0, 0.0));
    assert_eq!(bitmap.float3_at(0, 1), Color3f::new(1.0, 1.0, 1.0));
    assert_eq!(bitmap.float3_at(1, 1), Color3f::new(1.0, 0.0, 1.0));
    assert_eq!(bitmap.float3_at(2, 1), Color3f::new(0.0, 1.0, 1.0));
    assert_eq!(bitmap.float3_at(3, 1), Color3f::new(1.0, 1.0, 1.0));
    assert_eq!(bitmap.float3_at(4, 1), Color3f::new(1.0, 0.0, 1.0));
    assert_eq!(bitmap.float3_at(0, 2), Color3f::new(0.0, 1.0, 0.0));
    assert_eq!(bitmap.float3_at(1, 2), Color3f::new(1.0, 0.0, 1.0));
    assert_eq!(bitmap.float3_at(2, 2), Color3f::new(0.0, 1.0, 0.0));
    assert_eq!(bitmap.float3_at(3, 2), Color3f::new(1.0, 0.0, 1.0));
    assert_eq!(bitmap.float3_at(4, 2), Color3f::new(1.0, 0.0, 0.0));
}

#[test]
fn read_write() {
    use std::path::PathBuf;
    // Reading a file and writing a file should result in the same image
    let root_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

    let mut input_filename = root_path.clone();
    input_filename.push("tests/data/color_5x3.exr");

    let bitmap = BitmapStorage::load_from_file(&input_filename, DataFormat::Rgb).unwrap();
    let input_data = bitmap.data.clone();

    let mut output_filename = root_path.clone();
    output_filename.push("tests/data/color_5x3_out.exr");

    BitmapStorage::new(bitmap.data, bitmap.resolution, DataFormat::Rgb)
        .write(&output_filename, true);

    let bitmap = BitmapStorage::load_from_file(&output_filename, DataFormat::Auto).unwrap();
    let output_data = bitmap.data.clone();
    std::fs::remove_file(output_filename).expect("Couldn't delete test output file");
    assert_eq!(input_data, output_data);
}
