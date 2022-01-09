use super::TextureInterface;
use crate::{
    base::{
        bitmap::{from_data_format, BitmapStorage, DataFormat},
        records::ItsRecord,
        spectrum::{Spectrum, Zero},
        transform::{Transform2, Transform2Config},
        vector::*,
        Float,
    },
    gen_struct_config,
};
use std::{fmt::Debug, path::PathBuf};

#[cfg(feature = "spectral")]
use crate::base::spectrum::SampledWavelengths;

/// A bitmap texture
#[derive(Clone)]
pub struct Bitmap {
    /// The underlying data representing the bitmap texture
    bitmap: BitmapStorage,
    /// An optional transform to apply to the uv coordinates
    transform: Transform2,
    /// The mean value of the texture assuming elements of the texture to be vector of three floats
    mean: Vector3f,
    /// A rescaling factor applied to the output of the texture
    rescale: Float,
}

gen_struct_config!(BitmapConfig for Bitmap, {
    filename: PathBuf = PathBuf::new(),
    rescale: Float = 1.0,
    #[serde(deserialize_with="from_data_format")]
    format : DataFormat = DataFormat::Auto,
    transform: Transform2Config = Transform2Config::default(),
    #[serde(skip)]
    changed_filename: bool = false,
});

impl From<BitmapConfig> for Bitmap {
    /// Create a new bitmap texture from the given configuration file
    fn from(config: BitmapConfig) -> Bitmap {
        let bitmap = match BitmapStorage::load_from_file(&config.filename, config.format) {
            Ok(bitmap) => bitmap,
            Err(error) => {
                if config.filename == PathBuf::new() {
                    warn!("No filename specified, using a constant unit bitmap instead");
                } else {
                    error!("Error while loading bitmap from file : {}, using a constant unit bitmap instead", error);
                }
                let mut bitmap = BitmapStorage::from_float3(
                    vec![Vector3f::repeat(1.0)],
                    Vector2s::new(1, 1),
                    DataFormat::Rgb,
                );
                if config.format != DataFormat::Auto {
                    bitmap.convert_into(config.format);
                }
                bitmap
            }
        };
        let mean = bitmap
            .data()
            .chunks_exact(3)
            .fold(Vector3f::zero(), |res, vec| {
                res + Vector3f::from_fn(|i, _| vec[i])
            })
            / (bitmap.data().len() / 3) as Float;

        Bitmap {
            bitmap,
            transform: config.transform.into(),
            mean,
            rescale: config.rescale,
        }
    }
}

impl Bitmap {
    pub fn storage(&self) -> &BitmapStorage {
        &self.bitmap
    }

    pub fn set_rescale(&mut self, rescale: Float) {
        self.rescale = rescale;
    }
}

impl TextureInterface for Bitmap {
    fn eval(&self, its: &ItsRecord) -> Spectrum {
        #[cfg(feature = "rgb")]
        {
            self.eval_at(&its.uv)
        }
        #[cfg(feature = "spectral")]
        {
            self.eval_at(&its.uv, &its.wavelengths)
        }
    }

    /// Evaluates the underlying texture at a the given texture coordinate
    #[cfg(feature = "rgb")]
    fn eval_at(&self, uv: &Point2f) -> Spectrum {
        let mut uv = self.transform * uv;
        // Repeat textures
        uv = Point2f::from(uv.coords - uv.map(Float::floor).coords);
        let width = self.bitmap.width();
        let height = self.bitmap.height();
        // Image-space and uv-space are not the same
        // We can simply use v'= 1-v to get the correct pixel
        let mut pos = Vector2s::new(
            (uv.x * width as Float) as usize,
            ((1.0 - uv.y) * height as Float) as usize,
        );
        // Clamping to storage space
        if pos.x > width - 1 {
            pos.x = width - 1
        }
        if pos.y > height - 1 {
            pos.y = height - 1
        }
        self.bitmap.spectrum_at(pos.x, pos.y) * self.rescale
    }

    /// Evaluates the underlying texture at a the given texture coordinate and wavelengths
    #[cfg(feature = "spectral")]
    fn eval_at(&self, uv: &Point2f, wavelengths: &SampledWavelengths) -> Spectrum {
        let mut uv = self.transform * uv;
        // Repeat textures
        uv = Point2f::from(uv.coords - uv.map(Float::floor).coords);
        let width = self.bitmap.width();
        let height = self.bitmap.height();
        // Image-space and uv-space are not the same
        // We can simply use v'= 1-v to get the correct pixel
        let mut pos = Vector2s::new(
            (uv.x * width as Float) as usize,
            ((1.0 - uv.y) * height as Float) as usize,
        );
        // Clamping to storage space
        if pos.x > width - 1 {
            pos.x = width - 1
        }
        if pos.y > height - 1 {
            pos.y = height - 1
        }
        self.bitmap.spectrum_at(pos.x, pos.y, &wavelengths) * self.rescale
    }

    fn eval_float3(&self, uv: &Point2f) -> Vector3f {
        let mut uv = self.transform * uv;
        // Repeat textures
        uv = Point2f::from(uv.coords - uv.map(Float::floor).coords);
        let width = self.bitmap.width();
        let height = self.bitmap.height();
        // Image-space and uv-space are not the same
        // We can simply use v'= 1-v to get the correct pixel
        let mut pos = Vector2s::new(
            (uv.x * width as Float) as usize,
            ((1.0 - uv.y) * height as Float) as usize,
        );
        // Clamping to storage space
        if pos.x > width - 1 {
            pos.x = width - 1
        }
        if pos.y > height - 1 {
            pos.y = height - 1
        }
        self.bitmap.float3_at(pos.x, pos.y) * self.rescale
    }

    fn mean_float3(&self) -> Vector3f {
        self.mean * self.rescale
    }
}

impl Debug for Bitmap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BitmapTexture")
            .field("storage", &self.bitmap)
            .field("transform", &self.transform)
            .field("mean", &self.mean)
            .field("rescale", &self.rescale)
            .finish()
    }
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;
    use crate::{
        base::{
            configparsing::{
                ui::{
                    browse_bitmap_file, configure_filename, update_on_drag_or_lost_focus,
                    ConfigurableUi, UpdateWith,
                },
                TnkiConfigId,
            },
            filemanager::FileManager,
        },
        scene::SceneEdit,
    };
    use std::collections::HashMap;

    impl UpdateWith<BitmapConfig> for Bitmap {
        fn update_with(&mut self, config: BitmapConfig) {
            if config.changed_filename {
                let bitmap = match BitmapStorage::load_from_file(&config.filename, config.format) {
                    Ok(bitmap) => bitmap,
                    Err(error) => {
                        if config.filename == PathBuf::new() {
                            warn!("No filename specified, using a constant unit bitmap instead");
                        } else {
                            error!("Error while loading bitmap from file : {}, using a constant unit bitmap instead", error);
                        }
                        let mut bitmap = BitmapStorage::from_float3(
                            vec![Vector3f::repeat(1.0)],
                            Vector2s::new(1, 1),
                            DataFormat::Rgb,
                        );
                        if config.format != DataFormat::Auto {
                            bitmap.convert_into(config.format);
                        }
                        bitmap
                    }
                };
                let mean = bitmap
                    .data()
                    .chunks_exact(3)
                    .fold(Vector3f::zero(), |res, vec| {
                        res + Vector3f::from_fn(|i, _| vec[i])
                    })
                    / (bitmap.data().len() / 3) as Float;
                self.bitmap = bitmap;
                self.mean = mean;
            }
            self.transform = config.transform.into();
            self.rescale = config.rescale;
        }
    }

    impl ConfigurableUi for BitmapConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.vertical(|ui| {
                ui.label("filename");

                if let Some(new_filename) =
                    configure_filename(ui, &mut self.filename, &browse_bitmap_file)
                {
                    self.filename = new_filename;
                    self.changed_filename = true;
                    update_parent = true;
                } else {
                    self.changed_filename = false;
                }
                if !FileManager::exists(&self.filename) {
                    ui.indent(format!("filename_env_{:?}", self.id), |ui| {
                        ui.colored_label(
                            egui::Color32::from_rgb(200, 100, 100),
                            "File does not exist",
                        );
                    });
                }

                ui.horizontal(|ui| {
                    ui.label("rescale");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.rescale)
                                .speed(0.01)
                                .clamp_range(0.0..=Float::MAX)
                                .prefix("x: "),
                        ),
                        &mut update_parent,
                    );
                });
                ui.add_space(4.0);
                ui.group(|ui| {
                    ui.colored_label(egui::Color32::from_rgb(100, 150, 250), "\tuv_transform");
                    ui.add_space(-4.0);
                    ui.separator();
                    ui.vertical(|ui| {
                        if self.transform.configurable_ui(ui, ctx, scene_edits) {
                            update_parent = true;
                        }
                    });
                });
            });

            update_parent
        }
    }
}
