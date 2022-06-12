pub mod aov;

use crate::{
    base::{
        bbox::{Bbox2i, Bbox2u, Bbox2uConfig},
        bitmap::{BitmapStorage, DataFormat},
        spectrum::SPECTRUM_SAMPLES,
        vector::{Color3f, Point2f, Point2i, Point2u, Vector2f, Vector2s, Vector2u, Vector3f},
        Float, Int, ScalarFloat, UInt,
    },
    filters::{gaussian::GaussianConfig, RecFilter, RecFilterConfig, RecFilterInterface},
    gen_struct_config,
    samplers::{Sampler, SamplerInterface},
};

use rayon::iter::{IntoParallelIterator, ParallelIterator};
use spin::{Mutex, RwLock};
use std::{
    cmp::Ordering,
    fmt::Debug,
    iter::StepBy,
    ops::Range,
    sync::atomic::{AtomicBool, Ordering as AtomicOrdering},
};

#[cfg(feature = "forward_autodiff")]
use crate::base::FloatTrait;

pub use aov::{Aov, AovDescription};

use self::aov::{AovData, AovInterface};

/// Film block size
pub const BLOCK_SIZE: UInt = 32;
/// Filter resolution used for the pre-calculated table
const FILTER_RES: usize = 32;

#[derive(Default, Debug, Clone)]
pub struct Pixel {
    /// Sum of the filter-weighted radiance estimates
    pub radiance_estimate: Color3f,
    /// Sumed filter weights (sums to number of contributions for a box filter)
    /// In preview mode we use negative weights to indicate temporary values that need to be overwritten
    pub filter_weights: Float,
}

pub struct Film {
    pub aspect_ratio: Float,
    pub resolution: Vector2u,
    pub cropped_res: Vector2u,
    pub inv_resolution: Vector2f,
    /// The bounds of the final stored image
    bounds: Bbox2i,
    /// The bounds in which the image has to be sampled to avoid artefacts at borders
    /// i.e always larger or equal than the storage_bounds
    sampling_bounds: Bbox2i,
    /// The splatted values
    pixels: Vec<RwLock<Pixel>>,
    aovs: Option<Vec<Aov>>,
    pub filter: RecFilter,
    /// A precomputed table of filter values for fast lookup
    filter_table: Vec<Float>,
    /// How the stored film should be written to disk
    pub output_format: DataFormat,
    /// Pixel filter extent of the underlying filter
    filter_extent: usize,
    /// Has a new block been merged into the film since the last pixel buffer update?
    merged_new_block: AtomicBool,
}

gen_struct_config!(FilmConfig for Film, {
    width: UInt = 960,
    height: UInt = 540,
    output_format: DataFormat = DataFormat::Auto,
    crop_region: Option<Bbox2uConfig> = None,
    filter: RecFilterConfig = RecFilterConfig::Gaussian(GaussianConfig::default()),
});

#[derive(Debug, Clone, Copy)]
pub struct PreviewModeConfig {
    pub steps_left: i8,
    pub down_sampling_factor: u8,
}

impl PreviewModeConfig {
    pub fn new(steps_left: i8, down_sampling_factor: u8) -> Self {
        PreviewModeConfig {
            steps_left,
            down_sampling_factor,
        }
    }
}

/// To provide a clean film without possible loss of pixel data we always wipe its content
/// To also copy the pixel data use the clone_with_data function instead
impl Clone for Film {
    fn clone(&self) -> Self {
        let cleared_pixel_data = std::iter::repeat_with(RwLock::default)
            .take((self.resolution.x * self.resolution.y) as usize)
            .collect();
        Film {
            aspect_ratio: self.aspect_ratio,
            resolution: self.resolution,
            cropped_res: self.cropped_res,
            inv_resolution: self.inv_resolution,
            bounds: self.bounds.clone(),
            sampling_bounds: self.sampling_bounds.clone(),
            pixels: cleared_pixel_data,
            aovs: None,
            filter: self.filter.clone(),
            filter_table: self.filter_table.clone(),
            output_format: self.output_format,
            filter_extent: self.filter_extent,
            merged_new_block: AtomicBool::new(false),
        }
    }
}

impl From<FilmConfig> for Film {
    fn from(config: FilmConfig) -> Film {
        let resolution = Vector2u::new(config.width, config.height);

        let crop_region: Option<Bbox2u> = config
            .crop_region
            .map(|crop_region_config| crop_region_config.into());

        let cropped_res = match &crop_region {
            None => resolution,
            Some(bbox) => bbox.extent(),
        };

        let bounds = match crop_region {
            None => Bbox2i::new(
                Point2i::origin(),
                Point2i::new(resolution.x as Int, resolution.y as Int),
            ),
            Some(bbox) => Bbox2i::from(bbox),
        };

        let filter: RecFilter = config.filter.into();

        // Precompute the extent of the filter needed to lookup the filter table from the film blocks
        let filter_extent = ScalarFloat::from((2.0 * filter.radius()).ceil()) as usize + 1;

        let sampling_bounds = Film::compute_sampling_bounds(&bounds, filter.radius());

        let aspect_ratio = resolution.x as ScalarFloat / resolution.y as ScalarFloat;

        let pixels = std::iter::repeat_with(|| RwLock::new(Pixel::default()))
            .take((resolution.x * resolution.y) as usize)
            .collect();

        // Precompute the filter weights table asumming separable and radially symetric filters
        let filter_table: Vec<Float> = (0..=FILTER_RES)
            .map(|i| {
                let pos = ((i as ScalarFloat) * filter.radius()) / FILTER_RES as ScalarFloat;
                if i == FILTER_RES {
                    Float::from(0.0)
                } else {
                    filter.eval(pos)
                }
            })
            .collect();

        Film {
            aspect_ratio: Float::from(aspect_ratio),
            resolution,
            inv_resolution: Vector2f::new(
                1.0 / resolution.x as ScalarFloat,
                1.0 / resolution.y as ScalarFloat,
            ),
            cropped_res,
            bounds,
            sampling_bounds,
            pixels,
            aovs: None,
            filter,
            filter_table,
            filter_extent,
            output_format: config.output_format,
            merged_new_block: AtomicBool::new(false),
        }
    }
}

impl Film {
    /// This function allows to clone a film with its current pixel data, however, it is the user's
    /// task to make sure the obtained data is consistent since it could be read and written by other threads
    /// at the same time.
    pub fn clone_with_data(&self) -> Film {
        let pixel_data = self
            .pixels
            .iter()
            .map(|pixel_lock| {
                let pixel = pixel_lock.read();
                RwLock::new(pixel.clone())
            })
            .collect();

        Film {
            aspect_ratio: self.aspect_ratio,
            resolution: self.resolution,
            cropped_res: self.cropped_res,
            inv_resolution: self.inv_resolution,
            bounds: self.bounds.clone(),
            sampling_bounds: self.sampling_bounds.clone(),
            pixels: pixel_data,
            aovs: self.aovs.clone(),
            filter: self.filter.clone(),
            filter_table: self.filter_table.clone(),
            output_format: self.output_format,
            filter_extent: self.filter_extent,
            merged_new_block: AtomicBool::new(false),
        }
    }

    pub fn clear(&self) {
        self.pixels
            .iter()
            .for_each(|pixel| *pixel.write() = Pixel::default());
        if let Some(aovs) = &self.aovs {
            for aov in aovs {
                aov.clear();
            }
        }
    }

    pub fn set_aovs(&mut self, aov_descriptions_opt: Option<Vec<AovDescription>>) {
        if let Some(aov_descriptions) = aov_descriptions_opt {
            let mut aovs = Vec::new();
            for aov_description in aov_descriptions {
                let mut aov: Aov = aov_description.into();
                aov.init_data(self.resolution);
                aovs.push(aov);
            }

            self.aovs = Some(aovs);
        } else {
            self.aovs = None;
        }
    }

    pub fn aovs(&self) -> Option<&Vec<Aov>> {
        self.aovs.as_ref()
    }

    /** Compute the discrete pixel bounds to which samples can contribute to from two points in floating point value.
     *  We first convert from discrete to continuous pixel coordinates (A positive shift for the minimum (x,y)
     *  and a negative shift for the maximum (x,y)). We then account for the filter radius (continuous)
     *  and finally convert back to discrete boundaries by rounding outward.
     */
    fn compute_sampling_bounds(film_bounds: &Bbox2i, filter_radius: Float) -> Bbox2i {
        let half_pixel = Vector2f::repeat(0.5);
        let filter_radius = Vector2f::repeat(filter_radius);
        let min_bound = film_bounds.min.cast::<Float>() + half_pixel - filter_radius;
        let max_bound = film_bounds.max.cast::<Float>() - half_pixel + filter_radius;

        Bbox2i::new(
            Point2i::new(
                ScalarFloat::from(min_bound.x.floor()) as Int,
                ScalarFloat::from(min_bound.y.floor()) as Int,
            ),
            Point2i::new(
                ScalarFloat::from(max_bound.x.ceil()) as Int,
                ScalarFloat::from(max_bound.y.ceil()) as Int,
            ),
        )
    }

    pub fn updated(&self) -> bool {
        self.merged_new_block.load(AtomicOrdering::Relaxed)
    }

    /// Consumes a FilmBlock and writes its content to the main film
    pub fn merge_film_block(&self, film_block: FilmBlock) {
        let film_block_min_x = film_block.bounds.min.x as usize;
        let film_width = self.resolution.x as usize;
        let start_index = (film_block.bounds.min.y as usize) * film_width + film_block_min_x;
        let mut running_index = start_index;

        let mut column_processed = 0;

        for (i, pixel) in film_block.data.iter().enumerate() {
            let mut pixel_mutex = self.pixels[running_index].write();

            // In preview mode we use negative weights to indicate temporary values
            if pixel_mutex.filter_weights < 0.0 {
                pixel_mutex.radiance_estimate = pixel.radiance_estimate;
                pixel_mutex.filter_weights = pixel.filter_weights;

                if let Some(aov_data_vec) = film_block.aov_data.as_ref().map(|data| &data[i]) {
                    for (aov_data_block, aov_film) in
                        aov_data_vec.iter().zip(self.aovs.as_ref().unwrap())
                    {
                        aov_film.set_data_at(running_index, aov_data_block);
                    }
                }
            } else {
                pixel_mutex.radiance_estimate += pixel.radiance_estimate;
                pixel_mutex.filter_weights += pixel.filter_weights;

                if let Some(aov_data_vec) = film_block.aov_data.as_ref().map(|data| &data[i]) {
                    for (aov_data_block, aov_film) in
                        aov_data_vec.iter().zip(self.aovs.as_ref().unwrap())
                    {
                        aov_film.add_data_at(running_index, aov_data_block);
                    }
                }
            }
            drop(pixel_mutex);

            if column_processed == (film_block.bounds_width - 1) {
                running_index += film_width - film_block.bounds_width + 1;
                column_processed = 0;
            } else {
                running_index += 1;
                column_processed += 1;
            }
        }
        self.merged_new_block.store(true, AtomicOrdering::Relaxed);
    }

    /// Merges a film block where the computed pixels need to be rescaled by a correction factor
    /// that corresponds to the seeded path's mean luminance over the average computed
    /// luminance in the film block.
    /// This is used by techniques that rely on the metropolis-hasting sampling algorithm only.
    pub fn merge_mlt_film_block(&self, mut film_block: FilmBlock, mean_seed_path_luminance: Float) {
        let mut avg_luminance = film_block
            .data
            .iter()
            .map(|pixel| pixel.radiance_estimate.y)
            .sum::<Float>();
        avg_luminance /= film_block.data.len() as ScalarFloat;
        let luminance_weight = avg_luminance / mean_seed_path_luminance;

        // We set the filter weight to the appropriate correction factor.
        // The filtering has already been accounted for when computing the avg_luminance in the block.
        for pixel in &mut film_block.data {
            pixel.filter_weights = luminance_weight;
        }
        self.merge_film_block(film_block)
    }

    /// Returns a copy of the film's pixel buffer (if aov_channel is -1) or the aov buffer for the specified channel
    /// In opposition to `copy_data_lazy` this function guarantees a perfect copy of the
    /// curent film's stored data and will not check if a new block was merged into the film. However it is a blocking
    /// operation if any other read is performed simultaneously.
    /// This is mainly usefull if the render process is not ongoing and a the exact data buffer needs to be returned
    pub fn copy_data(&self, aov_channel: i32) -> Vec<f32> {
        if aov_channel == -1 {
            self.pixels
                .iter()
                .flat_map(|pixel| {
                    let pixel = pixel.read();
                    vec![
                        ScalarFloat::from(pixel.radiance_estimate.x) as f32,
                        ScalarFloat::from(pixel.radiance_estimate.y) as f32,
                        ScalarFloat::from(pixel.radiance_estimate.z) as f32,
                        ScalarFloat::from(pixel.filter_weights) as f32,
                    ]
                })
                .collect::<Vec<f32>>()
        } else {
            // aov data
            let aovs = self.aovs.as_ref().expect("No AOVs stored in film!");

            // 4 channels for rgba
            let padding = 4 - aovs[aov_channel as usize].element_size() as i32;
            assert!(padding >= 0);

            aovs[aov_channel as usize].filtered_flattened_f32_data(&self.pixels, padding as usize)
        }
    }

    /// Lazily returns a copy of the film's pixel buffer (if aov_channel is -1) or the aov buffer for the specified channel if a new block was merged in the film
    /// This function will never block and will put black pixels in the returned buffer if there are concurrent
    /// acceses to the pixel being read.
    pub fn copy_data_lazy(&self, aov_channel: i32) -> Option<Vec<f32>> {
        if self.merged_new_block.swap(false, AtomicOrdering::Relaxed) {
            if aov_channel == -1 {
                // pixel buffer
                Some(
                    self.pixels
                        .iter()
                        .flat_map(|pixel| {
                            if let Some(pixel) = pixel.try_read() {
                                vec![
                                    ScalarFloat::from(pixel.radiance_estimate.x) as f32,
                                    ScalarFloat::from(pixel.radiance_estimate.y) as f32,
                                    ScalarFloat::from(pixel.radiance_estimate.z) as f32,
                                    ScalarFloat::from(pixel.filter_weights) as f32,
                                ]
                            } else {
                                vec![0.0; 4]
                            }
                        })
                        .collect::<Vec<f32>>(),
                )
            } else {
                // aov data
                let aovs = self.aovs.as_ref().expect("No AOVs stored in film!");

                // 4 channels for rgba
                let padding = 4 - aovs[aov_channel as usize].element_size() as i32;
                assert!(padding >= 0);
                Some(
                    aovs[aov_channel as usize]
                        .filtered_flattened_f32_data(&self.pixels, padding as usize),
                )
            }
        } else {
            None
        }
    }

    /// Returns the bounds of the film
    pub fn bounds(&self) -> &Bbox2i {
        &self.bounds
    }

    /// Returns the bounds of the film
    pub fn sampling_bounds(&self) -> &Bbox2i {
        &self.sampling_bounds
    }

    /// Returns the extent of pixel filter used
    pub fn filter_extent(&self) -> usize {
        self.filter_extent
    }

    /// Returns the image in the film after dividing by the filter weights
    pub fn create_bitmap_from_film(&self) -> BitmapStorage {
        let flattened_data: Vec<Float> = self
            .pixels
            .iter()
            .flat_map(|p| {
                let pixel_read = p.read();
                if pixel_read.filter_weights != 0.0 {
                    let inv_filter_weight = 1.0 / pixel_read.filter_weights;
                    vec![
                        pixel_read.radiance_estimate.x * inv_filter_weight,
                        pixel_read.radiance_estimate.y * inv_filter_weight,
                        pixel_read.radiance_estimate.z * inv_filter_weight,
                    ]
                } else {
                    vec![Float::from(0.0); 3]
                }
            })
            .collect();
        debug_assert!(flattened_data.len() == (self.resolution.x * self.resolution.y * 3) as usize);

        // The film internally always stores the estimates in XYZ
        // If auto was specified we convert the bitmap to RGB values
        let mut bitmap = BitmapStorage::new(
            flattened_data,
            Vector2s::new(self.resolution.x as usize, self.resolution.y as usize),
            DataFormat::Xyz,
        );
        if self.output_format == DataFormat::Xyz {
            return bitmap;
        }

        let output_format = if self.output_format == DataFormat::Auto {
            DataFormat::Rgb
        } else {
            self.output_format
        };
        bitmap.convert_into(output_format);
        bitmap
    }

    /// Returns the image in the film after dividing by the filter weights
    pub fn create_aov_bitmaps_from_film(&self) -> Vec<BitmapStorage> {
        let mut bitmaps = Vec::new();
        if let Some(aovs) = self.aovs.as_ref() {
            for aov in aovs {
                let flattened_data: Vec<Float> = aov.filtered_flattened_data(&self.pixels);

                debug_assert!(
                    flattened_data.len()
                        == (self.resolution.x * self.resolution.y) as usize * aov.element_size()
                );

                // The film internally always stores the estimates in XYZ
                // If auto was specified we convert the bitmap to RGB values
                let bitmap = BitmapStorage::new(
                    flattened_data,
                    Vector2s::new(self.resolution.x as usize, self.resolution.y as usize),
                    aov.data_format(),
                );

                bitmaps.push(bitmap)
            }
        }
        bitmaps
    }
}

impl Debug for Film {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Film")
            .field("resolution", &self.cropped_res)
            .finish()
    }
}

pub struct FilmBlock<'film> {
    film: &'film Film,
    data: Vec<Pixel>,
    aov_data: Option<Vec<Vec<AovData>>>,
    /// The pixel area cropped to the film size (ignoring filtering)
    bounds: Bbox2i,
    bounds_width: usize,
    bounds_height: usize,
    /// The entire pixel area handled by this block (with filtering)
    pixel_area: Bbox2i,
    /// Pre-allocated vector of weights used for pixel filtering
    filter_weights_x: Vec<Float>,
    /// Pre-allocated vector of weights used for pixel filtering
    filter_weights_y: Vec<Float>,
    filter_lookup_rescale: Float,
    preview_mode_config: Option<PreviewModeConfig>,
}

impl Debug for FilmBlock<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FilmBlock")
            .field("film", &self.film)
            .field("data", &String::from("(omitted)"))
            .field("bounds", &self.bounds)
            .field("bounds_width", &self.bounds_width)
            .field("bounds_height", &self.bounds_height)
            .field("pixel_area", &self.pixel_area)
            .field("filter_weights_x", &String::from("(omitted)"))
            .field("filter_weights_y", &String::from("(omitted)"))
            .field("filter_lookup_rescale", &self.filter_lookup_rescale)
            .finish()
    }
}

impl<'film> FilmBlock<'film> {
    /// Create a new film block with the specified bounds, i.e. the region for which this
    /// FilmBlock is responsible. The pixel area on the other hand is defined
    pub fn new(
        film: &'film Film,
        bounds: Bbox2i,
        pixel_area: Bbox2i,
        preview_mode_config: Option<PreviewModeConfig>,
    ) -> FilmBlock<'film> {
        let len = bounds.volume() as usize;

        let bounds_width = (bounds.max.x - bounds.min.x) as usize;
        let bounds_height = (bounds.max.y - bounds.min.y) as usize;

        let pixel_filter_extent = film.filter_extent();

        let aov_data: Option<Vec<Vec<AovData>>> = film.aovs.as_ref().map(|aovs| {
            let aov_block_data: Vec<AovData> = aovs
                .iter()
                .map(|aov| vec![Float::from(0.0); aov.element_size()])
                .collect();
            vec![aov_block_data; len]
        });

        FilmBlock {
            film,
            data: vec![Pixel::default(); len],
            aov_data,
            bounds,
            bounds_width,
            bounds_height,
            pixel_area,
            filter_weights_x: vec![Float::from(0.0); pixel_filter_extent],
            filter_weights_y: vec![Float::from(0.0); pixel_filter_extent],
            filter_lookup_rescale: FILTER_RES as ScalarFloat / film.filter.radius(),
            preview_mode_config,
        }
    }

    /// Returns a reference to the underlying film
    pub fn film(&self) -> &'film Film {
        self.film
    }

    /// Returns the bounds of the film block
    pub fn bounds(&self) -> &Bbox2i {
        &self.bounds
    }

    pub fn is_preview_block(&self) -> bool {
        self.preview_mode_config
            .map(|p| p.steps_left > 0)
            .unwrap_or(false)
    }

    /// Returns an iterator to the processable (x,y) coordinates of the film block
    pub fn pixel_area_iter(&self) -> (StepBy<Range<Int>>, StepBy<Range<Int>>) {
        // 2^(steps+1)
        let step_size = self.preview_mode_config.map_or(1, |config| {
            if config.steps_left > 0 {
                config.down_sampling_factor << config.steps_left
            } else {
                1
            }
        });
        (
            (self.pixel_area.min.x..self.pixel_area.max.x).step_by(step_size as usize),
            (self.pixel_area.min.y..self.pixel_area.max.y).step_by(step_size as usize),
        )
    }

    fn add_contribution(
        &mut self,
        pos: Point2i,
        weighted_radiance_estimate: Color3f,
        filter_weight: Float,
    ) {
        // TODO: do this before and work in each tile's local coordinate system
        let width = self.bounds.max.x - self.bounds.min.x;
        let offset = (pos.x - self.bounds.min.x) + (pos.y - self.bounds.min.y) * width;
        let pixel = &mut self.data[offset as usize];
        pixel.radiance_estimate += weighted_radiance_estimate;
        pixel.filter_weights += filter_weight;
    }

    fn add_aov_contributions(
        &mut self,
        pos: Point2i,
        aov_data_contributions: &Vec<AovData>,
        filter_weight: Float,
    ) {
        // TODO: do this before and work in each tile's local coordinate system
        let width = self.bounds.max.x - self.bounds.min.x;
        let offset = (pos.x - self.bounds.min.x) + (pos.y - self.bounds.min.y) * width;
        let aov_data_vec = &mut self.aov_data.as_mut().unwrap()[offset as usize];
        for (aov_data, aov_data_contribution) in aov_data_vec
            .iter_mut()
            .zip(aov_data_contributions.into_iter())
        {
            for (data, aov_data_elem) in aov_data.iter_mut().zip(aov_data_contribution.into_iter())
            {
                if !aov_data_elem.is_finite() {
                    error!(
                        "Got invalid aov value : {:?}, discarding sample",
                        aov_data_elem
                    );
                    continue;
                }
                *data += aov_data_elem * filter_weight;
            }
        }
    }

    /// Add a contribution to the FilmBlock, Li estimate, sample_weight for realistic cameras
    /// (1.0 for thinlens/perspective camera) multiplied by the spectral weight associated to the selected wavelength (for rgb this is simply 1)
    pub fn add_sample(
        &mut self,
        pos: Point2f,
        radiance_estimate: Color3f,
        sample_weight: ScalarFloat,
        aov_data: Option<Vec<AovData>>,
    ) {
        let weighted_radiance_estimate = radiance_estimate * sample_weight;

        if !weighted_radiance_estimate.x.is_finite()
            || !weighted_radiance_estimate.y.is_finite()
            || !weighted_radiance_estimate.z.is_finite()
        {
            error!(
                "Got invalid radiance value : {:?}, discarding sample",
                weighted_radiance_estimate.as_slice()
            );
            return;
        }

        if let Some(active_preview_mode) = self.preview_mode_config.and_then(|config| {
            if config.steps_left > 0 {
                Some(config)
            } else {
                None
            }
        }) {
            // We use a simple box filter and splat the values to the full resolution film
            let step_size =
                (active_preview_mode.down_sampling_factor << active_preview_mode.steps_left) as i32;

            let discrete_pixel = Point2i::new(
                ScalarFloat::from(pos.x) as Int,
                ScalarFloat::from(pos.y) as Int,
            );

            // Loop over pixel range of current preview step
            for y in discrete_pixel.y..(discrete_pixel.y + step_size) {
                for x in discrete_pixel.x..(discrete_pixel.x + step_size) {
                    // We use NEGATIVE weights to indicate an invalid pixel buffer that needs to be overwritten
                    let discrete_pos = Point2i::new(x, y);
                    if self.bounds.contains_exclusive(&discrete_pos) {
                        self.add_contribution(
                            discrete_pos,
                            weighted_radiance_estimate,
                            Float::from(-1.0),
                        );
                        if let Some(aov_data_contributions) = aov_data.as_ref() {
                            self.add_aov_contributions(
                                discrete_pos,
                                aov_data_contributions,
                                Float::from(-1.0),
                            );
                        }
                    }
                }
            }
        } else {
            // Compute discrete pixel bounds to which samples can contribute to
            let half_pixel = Vector2f::new(0.5, 0.5);
            let filter_radius = self.film.filter.radius();
            let filter_radius = Vector2f::new(filter_radius, filter_radius);
            let min_bound = pos - half_pixel - filter_radius;
            let max_bound = pos - half_pixel + filter_radius;

            let block_bounds = Bbox2i::new(
                Point2i::new(
                    ScalarFloat::from(min_bound.x.ceil()) as Int,
                    ScalarFloat::from(min_bound.y.ceil()) as Int,
                ),
                Point2i::new(
                    ScalarFloat::from(max_bound.x.floor()) as Int + 1,
                    ScalarFloat::from(max_bound.y.floor()) as Int + 1,
                ),
            );

            // Clip to the block bounds
            let pos_bbox = block_bounds.intersect(&self.bounds);

            let discrete_pos = pos - Point2f::new(0.5, 0.5);

            // Pre-lookup needed filter weights values for the block
            self.filter_weights_x = (pos_bbox.min.x..pos_bbox.max.x)
                .map(|x| {
                    self.film.filter_table[ScalarFloat::from(
                        (x as ScalarFloat - discrete_pos.x).abs() * self.filter_lookup_rescale,
                    ) as usize]
                })
                .collect();

            self.filter_weights_y = (pos_bbox.min.y..pos_bbox.max.y)
                .map(|y| {
                    self.film.filter_table[ScalarFloat::from(
                        (y as ScalarFloat - discrete_pos.y).abs() * self.filter_lookup_rescale,
                    ) as usize]
                })
                .collect();

            // Loop over filter support and update pixel values with filtered sample contribution
            for (idx_y, y) in (pos_bbox.min.y..pos_bbox.max.y).enumerate() {
                for (idx_x, x) in (pos_bbox.min.x..pos_bbox.max.x).enumerate() {
                    let filter_weight = self.filter_weights_x[idx_x] * self.filter_weights_y[idx_y];
                    let discrete_pos = Point2i::new(x, y);
                    self.add_contribution(
                        discrete_pos,
                        weighted_radiance_estimate * filter_weight,
                        filter_weight,
                    );
                    if let Some(aov_data_contributions) = aov_data.as_ref() {
                        self.add_aov_contributions(
                            discrete_pos,
                            aov_data_contributions,
                            filter_weight,
                        );
                    }
                }
            }
        }
    }
}

/// Possible directions in which to process the block with the spiral pattern
#[derive(Copy, Clone, Debug)]
enum BlockDirection {
    Left = 0,
    Down = 1,
    Right = 2,
    Up = 3,
}

impl PartialEq<isize> for BlockDirection {
    fn eq(&self, other: &isize) -> bool {
        (*self as isize).eq(other)
    }
}

impl PartialOrd<isize> for BlockDirection {
    fn partial_cmp(&self, other: &isize) -> Option<Ordering> {
        (*self as isize).partial_cmp(other)
    }
}

impl From<isize> for BlockDirection {
    fn from(i: isize) -> Self {
        match i {
            0 => BlockDirection::Left,
            1 => BlockDirection::Down,
            2 => BlockDirection::Right,
            3 => BlockDirection::Up,
            _ => panic!("impossible conversion"),
        }
    }
}

/**
 *  A parallel and thread-safe film block generator.
 *  Different generating pattern can be used to initialize the block generator.
 *  The default implementation uses a spiral pattern starting from the center of the screen
 *  to allow a quick previsualisation of a render.
 *  
 *  Note that using the generator for progressive rendering will add some overhead due
 *  to threads waiting for the mutex to be freed. However, in practice, this overhead
 *  is usually small in comparison to the overall render time as cache coherence is still
 *  well maintained.
 */
#[derive(Debug)]
pub struct FilmBlockGenerator<'film> {
    film: &'film Film,
    sampler: &'film Sampler,
    sampling_bounds: Bbox2i,
    film_bounds: Bbox2i,
    /// The currently processed block, using signed integer for boundary
    /// logic in spiral construction
    num_blocks: Point2u,
    total_num_blocks: UInt,
    mutable_data: Mutex<FilmBlockGeneratorMutData>,
}

impl<'film> FilmBlockGenerator<'film> {
    fn advance_block_generator(&self, mut_data: &mut spin::MutexGuard<FilmBlockGeneratorMutData>) {
        mut_data.round_blocks_left -= 1;

        if mut_data.round_blocks_left != 0 {
            loop {
                match mut_data.current_direction {
                    0 => {
                        mut_data.processed_block.x -= 1;
                    }
                    1 => {
                        mut_data.processed_block.y += 1;
                    }
                    2 => {
                        mut_data.processed_block.x += 1;
                    }
                    3 => {
                        mut_data.processed_block.y -= 1;
                    }
                    _ => unreachable!(),
                }

                mut_data.left_steps -= 1;

                if mut_data.left_steps == 0 {
                    mut_data.current_direction = (mut_data.current_direction + 1) % 4;

                    if mut_data.current_direction == 0 || mut_data.current_direction == 2 {
                        mut_data.next_max_steps += 1;
                    }
                    mut_data.left_steps = mut_data.next_max_steps;
                }

                if mut_data.processed_block.x >= 0
                    && mut_data.processed_block.y >= 0
                    && mut_data.processed_block.x < self.num_blocks.x as Int
                    && mut_data.processed_block.y < self.num_blocks.y as Int
                {
                    break;
                }
            }
        } else {
            // In case we finished a round reset the block generator for the next round
            mut_data.num_rounds_left -= 1;
            mut_data.round_blocks_left = self.num_blocks.x * self.num_blocks.y;
            mut_data.processed_block.x = self.num_blocks.x as Int / 2;
            mut_data.processed_block.y = self.num_blocks.y as Int / 2;
            mut_data.current_direction = 0;
            mut_data.next_max_steps = 1;
            mut_data.left_steps = 1;

            // And decrement the number of preview iterations while adjusting the total number of rounds left
            if let Some(config) = mut_data.preview_mode_config.as_mut() {
                if config.steps_left >= 0 {
                    config.steps_left -= 1;
                } else {
                    mut_data.preview_mode_config.take();
                }
            };
        }
    }
}

/// Internal structure to hold the mutable data needed to generate film blocks
#[derive(Debug)]
struct FilmBlockGeneratorMutData {
    processed_block: Point2i,
    /**
     *  The number of times the block generator will process all the blocks.
     *  When rendering in progressive mode this will correspond to the number of samples used.
     */
    num_rounds_left: UInt,
    // Directions : 0 = left, 1 = down, 2 = right, 3 = up
    current_direction: u8,
    left_steps: UInt,
    next_max_steps: UInt,
    round_blocks_left: UInt,
    /// An optional configuration when using the preview mode
    preview_mode_config: Option<PreviewModeConfig>,
}

impl<'sampler> FilmBlockGenerator<'sampler> {
    pub fn new(
        film: &'sampler Film,
        sampler: &'sampler Sampler,
        preview_mode_config: Option<PreviewModeConfig>,
    ) -> FilmBlockGenerator<'sampler> {
        let spp = sampler.samples_per_pixel();
        let samples_per_progression = sampler.samples_per_progression();

        let sampling_bounds = film.sampling_bounds().clone();
        let film_bounds = film.bounds().clone();

        // Compute number of tiles to use for parallel rendering
        let sampling_extent = sampling_bounds.extent();

        let num_blocks = Point2u::new(
            (sampling_extent.x as UInt + BLOCK_SIZE - 1) / BLOCK_SIZE,
            (sampling_extent.y as UInt + BLOCK_SIZE - 1) / BLOCK_SIZE,
        );

        let mut num_rounds = if spp % samples_per_progression != 0 {
            ((spp / samples_per_progression) + 1) as UInt
        } else {
            (spp / samples_per_progression) as UInt
        };

        num_rounds += preview_mode_config.map_or(0, |config| config.steps_left) as UInt;

        FilmBlockGenerator {
            film,
            sampler,
            sampling_bounds,
            film_bounds,
            num_blocks,
            total_num_blocks: num_blocks.x * num_blocks.y * num_rounds,
            mutable_data: Mutex::new(FilmBlockGeneratorMutData {
                processed_block: Point2i::new(num_blocks.x as Int / 2, num_blocks.y as Int / 2),
                num_rounds_left: num_rounds,
                current_direction: 0,
                left_steps: 1,
                next_max_steps: 1,
                round_blocks_left: num_blocks.x * num_blocks.y,
                preview_mode_config,
            }),
        }
    }

    /// Given an area of pixels that have to be sampled returns a film block with appropriate bounds
    fn next_block(
        &self,
        pixel_bounds: Bbox2i,
        preview_mode_config: Option<PreviewModeConfig>,
    ) -> FilmBlock<'sampler> {
        // Compute discrete pixel bounds to which samples can contribute to (note that this includes )
        let half_pixel = Vector2f::new(0.5, 0.5);
        let filter_radius = if preview_mode_config.map_or(false, |config| config.steps_left > 0) {
            // We use a simple box filter for the progressive preview steps
            Vector2f::new(0.5, 0.5)
        } else {
            Vector2f::new(self.film.filter.radius(), self.film.filter.radius())
        };

        let min_bound = pixel_bounds.min.cast::<Float>() - half_pixel - filter_radius;
        let max_bound = pixel_bounds.max.cast::<Float>() - half_pixel + filter_radius;

        let block_bounds = Bbox2i::new(
            Point2i::new(
                ScalarFloat::from(min_bound.x.ceil()) as Int,
                ScalarFloat::from(min_bound.y.ceil()) as Int,
            ),
            Point2i::new(
                ScalarFloat::from(max_bound.x.floor()) as Int + 1,
                ScalarFloat::from(max_bound.y.floor()) as Int + 1,
            ),
        );

        // Clip to film bounds
        let clipped_block_bounds = block_bounds.intersect(&self.film_bounds);

        FilmBlock::new(
            self.film,
            clipped_block_bounds,
            pixel_bounds,
            preview_mode_config,
        )
    }
}

/// Implementation of the Iterator trait for a FilmBlockGenerator
impl<'sampler> Iterator for FilmBlockGenerator<'sampler> {
    type Item = (FilmBlock<'sampler>, Sampler, usize);

    fn next(&mut self) -> Option<Self::Item> {
        // This locking is actually unecessary since this will only run single
        // threaded but it will never fail locking hence not an issue either
        let mut mut_data = self.mutable_data.lock();

        // If all the rounds have been completed
        if mut_data.num_rounds_left == 0 {
            None
        } else {
            let samples_per_progression = self.sampler.samples_per_progression();
            // Make sure we don't exceed the maximum number of samples specified for the last iteration
            let block_samples = if mut_data.num_rounds_left == 1 {
                let spp = self.sampler.samples_per_pixel();
                if spp % samples_per_progression != 0 {
                    spp - spp / samples_per_progression * samples_per_progression
                } else {
                    samples_per_progression
                }
            } else {
                samples_per_progression
            };

            let (x, y) = (mut_data.processed_block.x, mut_data.processed_block.y);
            let x_min = self.sampling_bounds.min.x + (x * BLOCK_SIZE as Int);
            let y_min = self.sampling_bounds.min.y + (y * BLOCK_SIZE as Int);
            let x_max = std::cmp::min(x_min + BLOCK_SIZE as Int, self.sampling_bounds.max.x);
            let y_max = std::cmp::min(y_min + BLOCK_SIZE as Int, self.sampling_bounds.max.y);
            let pixel_area_bounds =
                Bbox2i::new(Point2i::new(x_min, y_min), Point2i::new(x_max, y_max));

            let sampler_seed = x as UInt
                + self.num_blocks.x * (y as UInt + self.num_blocks.y * (mut_data.num_rounds_left));

            self.advance_block_generator(&mut mut_data);
            drop(mut_data);

            Some((
                self.next_block(pixel_area_bounds, None),
                self.sampler.clone_with(sampler_seed as u64),
                block_samples,
            ))
        }
    }
}

/// Implementation of rayon's parallel variant of the Iterator trait for a FilmBlockGenerator
impl<'a> ParallelIterator for FilmBlockGenerator<'a> {
    type Item = (FilmBlock<'a>, Sampler, usize);

    fn drive_unindexed<C>(self, consumer: C) -> C::Result
    where
        C: rayon::iter::plumbing::UnindexedConsumer<Self::Item>,
    {
        (0..self.total_num_blocks)
            .into_par_iter()
            .map(|_| {
                // We ensure that the data is never modified at the same using a global lock on the mutable data
                let mut mut_data = self.mutable_data.lock();

                let samples_per_progression = self.sampler.samples_per_progression();
                // Make sure we don't exceed the maximum number of samples specified for the last iteration
                let mut block_samples = if mut_data.num_rounds_left == 1 {
                    let spp = self.sampler.samples_per_pixel();
                    if spp % samples_per_progression != 0 {
                        spp - spp / samples_per_progression * samples_per_progression
                    } else {
                        samples_per_progression
                    }
                } else {
                    samples_per_progression
                };

                let (x, y) = (mut_data.processed_block.x, mut_data.processed_block.y);
                let x_min = self.sampling_bounds.min.x + (x * BLOCK_SIZE as Int);
                let y_min = self.sampling_bounds.min.y + (y * BLOCK_SIZE as Int);
                let x_max = std::cmp::min(x_min + BLOCK_SIZE as Int, self.sampling_bounds.max.x);
                let y_max = std::cmp::min(y_min + BLOCK_SIZE as Int, self.sampling_bounds.max.y);
                let pixel_area_bounds =
                    Bbox2i::new(Point2i::new(x_min, y_min), Point2i::new(x_max, y_max));

                let sampler_seed = x as UInt
                    + self.num_blocks.x
                        * (y as UInt + self.num_blocks.y * (mut_data.num_rounds_left));

                self.advance_block_generator(&mut mut_data);
                // We force the samples per progression to 1 during the preview
                let preview_mode_config = mut_data.preview_mode_config.as_ref().map(|config| {
                    if config.steps_left > 0 {
                        block_samples = 1;
                    };
                    *config
                });

                drop(mut_data);

                (
                    self.next_block(pixel_area_bounds, preview_mode_config),
                    self.sampler.clone_with(sampler_seed as u64),
                    block_samples,
                )
            })
            .drive_unindexed(consumer)
    }
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;
    use crate::{
        base::configparsing::{
            ui::{update_on_drag_or_lost_focus, ConfigurableUi, UpdateWith},
            TnkiConfigId,
        },
        scene::SceneEdit,
    };
    use std::collections::HashMap;

    impl UpdateWith<FilmConfig> for Film {}

    impl ConfigurableUi for FilmConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::Context,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.vertical_centered_justified(|ui| {
                ui.horizontal(|ui| {
                    ui.label("resolution");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.width)
                                .speed(1)
                                .clamp_range(1..=UInt::MAX)
                                .prefix("width: "),
                        ),
                        &mut update_parent,
                    );

                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.height)
                                .speed(1)
                                .clamp_range(1..=UInt::MAX)
                                .prefix("height: "),
                        ),
                        &mut update_parent,
                    );
                });

                ui.vertical(|ui| {
                    let mut use_crop = self.crop_region.is_some();

                    ui.checkbox(&mut use_crop, "use crop region");

                    // Create a new crop region
                    if use_crop && self.crop_region.is_none() {
                        self.crop_region = Some(Bbox2uConfig::new(
                            Point2u::new(0u32, 0),
                            Point2u::new(self.width, self.height),
                        ));
                    } else if !use_crop && self.crop_region.is_some() {
                        self.crop_region = None;
                        update_parent = true;
                    }
                    if let Some(crop_region) = &mut self.crop_region {
                        let width = self.width;
                        let height = self.height;
                        ui.indent("indent_crop_region", |ui| {
                            ui.horizontal(|ui| {
                                ui.label("top left:");
                                ui.add_space(31.0);

                                update_on_drag_or_lost_focus(
                                    ui.add(
                                        egui::DragValue::new(&mut crop_region.min[0])
                                            .speed(5)
                                            .clamp_range(0..=crop_region.max[0] - 1),
                                    ),
                                    &mut update_parent,
                                );

                                update_on_drag_or_lost_focus(
                                    ui.add(
                                        egui::DragValue::new(&mut crop_region.min[1])
                                            .speed(5)
                                            .clamp_range(0..=crop_region.max[1] - 1),
                                    ),
                                    &mut update_parent,
                                );
                            });

                            ui.horizontal(|ui| {
                                ui.label("bottom right:");
                                update_on_drag_or_lost_focus(
                                    ui.add(
                                        egui::DragValue::new(&mut crop_region.max[0])
                                            .speed(5)
                                            .clamp_range(crop_region.min[0]..=width),
                                    ),
                                    &mut update_parent,
                                );

                                update_on_drag_or_lost_focus(
                                    ui.add(
                                        egui::DragValue::new(&mut crop_region.max[1])
                                            .speed(5)
                                            .clamp_range(crop_region.min[1]..=height),
                                    ),
                                    &mut update_parent,
                                );
                            });
                        });
                    }
                });
            });

            ui.add_space(4.0);
            ui.group(|ui| {
                ui.colored_label(egui::Color32::from_rgb(100, 150, 250), "\tfilter");
                ui.add_space(-4.0);
                ui.separator();
                ui.vertical(|ui| {
                    update_parent =
                        self.filter.configurable_ui(ui, ctx, scene_edits) || update_parent;
                });
            });
            update_parent
        }
    }
}
