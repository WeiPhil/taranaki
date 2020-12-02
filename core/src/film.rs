use spin::Mutex;
use spin::RwLock;

use crate::{
    bbox::Bbox2i,
    bbox::Bbox2u,
    filters::{RecFilter, RecFilterPlugin},
    samplers::Independent,
    samplers::Sampler,
    utils::vector::Color3f,
    utils::vector::Point2i,
    utils::{
        vector::Point2u,
        vector::{Point2f, Vector2f, Vector2u},
        Float, Int, UInt,
    },
};
use rayon::iter::{IntoParallelIterator, ParallelIterator};

/// Film block size
const BLOCK_SIZE: UInt = 32;
/// Filter resolution used for the pre-calculated table
const FILTER_RES: usize = 32;

#[derive(Default, Debug, Clone)]
pub struct Pixel {
    // Sum of the filter-weighted radiance estimates
    pub radiance_estimate: Color3f,
    // Sumed filter weights (sums to number of contributions for a box filter)
    pub filter_weights: Float,
}

#[derive(Debug)]
pub struct Film {
    _resolution: Vector2u,
    pub cropped_res: Vector2u,
    pub inv_resolution: Vector2f,
    /// The bounds of the final stored image
    pub bounds: Bbox2i,
    /// The bounds in which the image has to be sampled to avoid artefacts at borders
    /// i.e always larger or equal than the storage_bounds
    pub sampling_bounds: Bbox2i,
    /// The splatted values
    pixels: Vec<RwLock<Pixel>>,
    _filename: String,
    pub filter: RecFilter,
    /// A precomputed table of filter values for fast lookup
    filter_table: Vec<Float>,
}

impl Film {
    pub fn new(
        resolution: Vector2u,
        crop_region: Option<Bbox2u>,
        rec_filter: RecFilter,
        _filename: String,
    ) -> Film {
        // TODO : Precompute filter weight table
        let cropped_res = match crop_region.clone() {
            None => resolution,
            Some(bbox) => bbox.extent(),
        };

        let bounds = match crop_region {
            None => Bbox2i::new(
                Point2i::zeros(),
                Point2i::new(resolution.x as Int, resolution.y as Int),
            ),
            Some(bbox) => Bbox2i::from(bbox),
        };

        let sampling_bounds = Film::sampling_bounds(&bounds, rec_filter.radius());

        let pixels = std::iter::repeat_with(|| RwLock::new(Pixel::default()))
            .take((cropped_res.x * cropped_res.y) as usize)
            .collect();

        // Precompute the filter weights table asumming separable and radially symetric filters
        let filter_table: Vec<Float> = (0..=FILTER_RES)
            .map(|i| {
                let pos = ((i as Float) * rec_filter.radius()) / FILTER_RES as Float;
                if i == FILTER_RES {
                    0.0
                } else {
                    rec_filter.eval(pos)
                }
            })
            .collect();

        Film {
            _resolution: resolution,
            inv_resolution: Vector2f::new(1.0 / resolution.x as Float, 1.0 / resolution.y as Float),
            cropped_res,
            bounds,
            sampling_bounds,
            pixels,
            _filename,
            filter: rec_filter,
            filter_table,
        }
    }

    /** Compute the discrete pixel bounds to which samples can contribute to from two points in floating point value.
     *  We first convert from discrete to continuous pixel coordinates (A positive shift for the minimum (x,y)
     *  and a negative shift for the maximum (x,y)). We then account for the filter radius (continuous)
     *  and finally convert back to discrete boundaries by rounding outward.
     */
    fn sampling_bounds(film_bounds: &Bbox2i, filter_radius: Float) -> Bbox2i {
        let half_pixel = Point2f::new(0.5, 0.5);
        let filter_radius = Point2f::new(filter_radius, filter_radius);
        let min_bound: Point2f =
            Point2f::new(film_bounds.min.x as Float, film_bounds.min.y as Float) + half_pixel
                - filter_radius;

        let max_bound: Point2f =
            Point2f::new(film_bounds.max.x as Float, film_bounds.max.y as Float) - half_pixel
                + filter_radius;

        Bbox2i::new(
            Point2i::new(min_bound.x.floor() as Int, min_bound.y.floor() as Int),
            Point2i::new(max_bound.x.ceil() as Int, max_bound.y.ceil() as Int),
        )
    }

    /// Consumes a FilmBlock and writes its content to the main film and uploads it to the gpu
    pub fn merge_film_block(&self, film_block: FilmBlock) {
        let film_block_min_x = film_block.bounds.min.x as usize;
        let film_width = (self.bounds.max.x - self.bounds.min.x) as usize;
        let start_index = (film_block.bounds.min.y as usize) * film_width + film_block_min_x;
        let mut running_index = start_index;

        let mut row_processed = 0;
        for pixel in film_block.data {
            let mut pixel_mutex = self.pixels[running_index].write();
            pixel_mutex.radiance_estimate += pixel.radiance_estimate;
            pixel_mutex.filter_weights += pixel.filter_weights;
            drop(pixel_mutex);

            if row_processed == (film_block.bounds_width - 1) {
                running_index += film_width - film_block.bounds_width + 1;
                row_processed = 0;
            } else {
                running_index += 1;
                row_processed += 1;
            }
        }
    }

    /// Returns the raw data stored in the film, storing the weights in the alpha channel
    pub fn get_pixel_data(&self) -> &Vec<RwLock<Pixel>> {
        &self.pixels
    }

    pub fn get_current_image(&self) -> Vec<Color3f> {
        self.pixels
            .iter()
            .map(|p| {
                let pixel_read = p.read();
                pixel_read.radiance_estimate / pixel_read.filter_weights
            })
            .collect::<Vec<Color3f>>()
    }
}

#[derive(Debug)]
pub struct FilmBlock<'film> {
    film: &'film Film,
    data: Vec<Pixel>,
    bounds: Bbox2i,
    bounds_width: usize,
    bounds_height: usize,
    pub pixel_area: Bbox2i,
    /// Pre-allocated vector of weights used for pixel filtering
    filter_weights_x: Vec<Float>,
    /// Pre-allocated vector of weights used for pixel filtering
    filter_weights_y: Vec<Float>,
    filter_lookup_rescale: Float,
}

impl<'film> FilmBlock<'film> {
    pub fn new(film: &'film Film, bounds: Bbox2i, pixel_area: Bbox2i) -> FilmBlock<'film> {
        let len = bounds.volume() as usize;

        let bounds_width = (bounds.max.x - bounds.min.x) as usize;
        let bounds_height = (bounds.max.y - bounds.min.y) as usize;

        let pixel_filter_extent = (2.0 * film.filter.radius()).ceil() as usize + 1;

        FilmBlock {
            film,
            data: vec![Pixel::default(); len], // use unsafe{std::mem::zeroed()} ?
            bounds,
            bounds_width,
            bounds_height,
            pixel_area,
            filter_weights_x: vec![0.0; pixel_filter_extent],
            filter_weights_y: vec![0.0; pixel_filter_extent],
            filter_lookup_rescale: FILTER_RES as Float / film.filter.radius(),
        }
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

    /// Add a contribution to the FilmBlock, Li estimate, sample_weight for realistic cameras (1.0 for thinlens/perspective camera)
    pub fn add_sample(&mut self, pos: Point2f, radiance_estimate: Color3f, sample_weight: Float) {
        // Compute discrete pixel bounds to which samples can contribute to
        let half_pixel = Point2f::new(0.5, 0.5);
        let filter_radius = self.film.filter.radius();
        let filter_radius = Point2f::new(filter_radius, filter_radius);
        let min_bound: Point2f = pos - half_pixel - filter_radius;
        let max_bound: Point2f = pos - half_pixel + filter_radius;

        let block_bounds = Bbox2i::new(
            Point2i::new(min_bound.x.ceil() as Int, min_bound.y.ceil() as Int),
            Point2i::new(max_bound.x.floor() as Int, max_bound.y.floor() as Int)
                + Point2i::new(1, 1),
        );

        // Clip to the block bounds
        let pos_bbox = block_bounds.intersect(&self.bounds);

        let discrete_pos = pos - Point2f::new(0.5, 0.5);

        // Pre-lookup needed filter weights values for the block
        self.filter_weights_x = (pos_bbox.min.x..pos_bbox.max.x)
            .map(|x| {
                self.film.filter_table
                    [((x as Float - discrete_pos.x).abs() * self.filter_lookup_rescale) as usize]
            })
            .collect();

        self.filter_weights_y = (pos_bbox.min.y..pos_bbox.max.y)
            .map(|y| {
                self.film.filter_table
                    [((y as Float - discrete_pos.y).abs() * self.filter_lookup_rescale) as usize]
            })
            .collect();

        // Loop over filter support and update pixel values with filtered sample contribution
        for (idx_y, y) in (pos_bbox.min.y..pos_bbox.max.y).enumerate() {
            for (idx_x, x) in (pos_bbox.min.x..pos_bbox.max.x).enumerate() {
                let filter_weight = self.filter_weights_x[idx_x] * self.filter_weights_y[idx_y];
                self.add_contribution(
                    Point2i::new(x, y),
                    radiance_estimate * sample_weight * filter_weight,
                    filter_weight,
                );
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

use std::cmp::Ordering;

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
pub struct FilmBlockGenerator<'film> {
    film: &'film Film,
    filter: RecFilter,
    sampling_bounds: Bbox2i,
    film_bounds: Bbox2i,
    /// The currently processed block
    processed_block: Mutex<Point2i>,
    num_blocks: Point2i,
    total_num_blocks: UInt,
    /**
     *  The number of times the block generator will process all the blocks.
     *  When rendering in progressive mode this will correspond to the number of samples used.
     *  This member is also responsible for the thread-safe block generation.
     */
    num_rounds: Int,
    num_rounds_left: Mutex<Int>,
    current_direction: Mutex<BlockDirection>,
    left_steps: Mutex<Int>,
    next_max_steps: Mutex<Int>,
    round_blocks_left: Mutex<Int>,
}

impl<'film> FilmBlockGenerator<'film> {
    pub fn new_batch(
        film: &'film Film,
        filter: RecFilter,
        sampling_bounds: Bbox2i,
        film_bounds: Bbox2i,
    ) -> FilmBlockGenerator<'film> {
        // Compute number of tiles to use for parallel rendering
        let sampling_extent = sampling_bounds.extent();

        let num_blocks = Point2i::new(
            (sampling_extent.x + BLOCK_SIZE as Int - 1) / BLOCK_SIZE as Int,
            (sampling_extent.y + BLOCK_SIZE as Int - 1) / BLOCK_SIZE as Int,
        );

        FilmBlockGenerator {
            film,
            filter,
            sampling_bounds,
            film_bounds,
            processed_block: Mutex::new(Point2i::new(
                (num_blocks.x / 2) as Int,
                (num_blocks.y / 2) as Int,
            )),
            num_blocks,
            total_num_blocks: (num_blocks.x * num_blocks.y) as UInt,
            num_rounds: 1,
            num_rounds_left: Mutex::new(1),
            current_direction: Mutex::new(BlockDirection::Left),
            left_steps: Mutex::new(1),
            next_max_steps: Mutex::new(1),
            round_blocks_left: Mutex::new(num_blocks.x * num_blocks.y),
        }
    }

    pub fn new_progressive(
        film: &'film Film,
        filter: RecFilter,
        sampling_bounds: Bbox2i,
        film_bounds: Bbox2i,
        spp: UInt,
    ) -> FilmBlockGenerator {
        // Compute number of tiles to use for parallel rendering
        let sampling_extent = sampling_bounds.extent();

        let num_blocks = Point2i::new(
            (sampling_extent.x + BLOCK_SIZE as Int - 1) / BLOCK_SIZE as Int,
            (sampling_extent.y + BLOCK_SIZE as Int - 1) / BLOCK_SIZE as Int,
        );

        FilmBlockGenerator {
            film,
            filter,
            sampling_bounds,
            film_bounds,
            processed_block: Mutex::new(Point2i::new(
                (num_blocks.x / 2) as Int,
                (num_blocks.y / 2) as Int,
            )),
            num_blocks,
            total_num_blocks: (num_blocks.x * num_blocks.y * spp as Int) as UInt,
            num_rounds: spp as Int,
            num_rounds_left: Mutex::new(spp as Int),
            current_direction: Mutex::new(BlockDirection::Left),
            left_steps: Mutex::new(1),
            next_max_steps: Mutex::new(1),
            round_blocks_left: Mutex::new(num_blocks.x * num_blocks.y),
        }
    }

    /// Given an area of pixels that have to be sampled returns a film block with appropriate bounds
    fn next_block(&self, pixel_bounds: Bbox2i) -> FilmBlock<'film> {
        // Compute discrete pixel bounds to which samples can contribute to (note that this includes )
        let half_pixel = Point2f::new(0.5, 0.5);
        let filter_radius = Point2f::new(self.filter.radius(), self.filter.radius());
        let min_bound: Point2f =
            Point2f::new(pixel_bounds.min.x as Float, pixel_bounds.min.y as Float)
                - half_pixel
                - filter_radius;

        let max_bound: Point2f =
            Point2f::new(pixel_bounds.max.x as Float, pixel_bounds.max.y as Float) - half_pixel
                + filter_radius;
        let block_bounds = Bbox2i::new(
            Point2i::new(min_bound.x.ceil() as Int, min_bound.y.ceil() as Int),
            Point2i::new(max_bound.x.floor() as Int, max_bound.y.floor() as Int)
                + Point2i::new(1, 1),
        );

        // Clip to film bounds
        let clipped_block_bounds = block_bounds.intersect(&self.film_bounds);

        FilmBlock::new(self.film, clipped_block_bounds, pixel_bounds)
    }
}

/// Implementation of the Iterator trait for a FilmBlockGenerator
impl<'film> Iterator for FilmBlockGenerator<'film> {
    type Item = (FilmBlock<'film>, Sampler);
    // fn next(&mut self) -> Option<Self::Item> {
    //     // Those mutex are actually unecessary since this will only run single threaded
    //     let mut num_rounds_left_mutex = self.num_rounds_left.lock();
    //     let mut processed_blocks_mutex = self.processed_block.lock();

    //     // In case we finished a round reset the block generator for the next round
    //     if *processed_blocks_mutex == self.num_blocks - Point2u::new(1, 1) {
    //         *num_rounds_left_mutex -= 1;
    //         processed_blocks_mutex.x = 0;
    //         processed_blocks_mutex.y = 0;
    //     }
    //     // If all the rounds have been completed stop
    //     if *num_rounds_left_mutex == 0 {
    //         None
    //     } else {
    //         let (x, y) = (processed_blocks_mutex.x, processed_blocks_mutex.y);
    //         let x_min = self.sampling_bounds.min.x + (x * BLOCK_SIZE) as Int;
    //         let x_max = std::cmp::min(x_min + BLOCK_SIZE as Int, self.sampling_bounds.max.x);
    //         let y_min = self.sampling_bounds.min.y + (y * BLOCK_SIZE) as Int;
    //         let y_max = std::cmp::min(y_min + BLOCK_SIZE as Int, self.sampling_bounds.max.y);
    //         let pixel_area_bounds =
    //             Bbox2i::new(Point2i::new(x_min, y_min), Point2i::new(x_max, y_max));

    //         processed_blocks_mutex.x += 1;
    //         if processed_blocks_mutex.x == self.num_blocks.x {
    //             processed_blocks_mutex.x = 0;
    //             processed_blocks_mutex.y += 1;
    //         }

    //         let seed = processed_blocks_mutex.x
    //             + self.num_blocks.x
    //                 * (processed_blocks_mutex.y + self.num_blocks.y * (*num_rounds_left_mutex));

    //         // We can safely drop the lock on the mutex at that point
    //         drop(num_rounds_left_mutex);
    //         drop(processed_blocks_mutex);

    //         Some((
    //             self.next_block(pixel_area_bounds),
    //             Sampler::Independent(Independent::new(seed)),
    //         ))
    //     }
    // }

    fn next(&mut self) -> Option<Self::Item> {
        // Those mutex are actually unecessary since this will only run single threaded
        let mut num_rounds_left_mutex = self.num_rounds_left.lock();
        let mut processed_block_mutex = self.processed_block.lock();
        let mut round_blocks_left_mutex = self.round_blocks_left.lock();

        // If all the rounds have been completed stop
        if *num_rounds_left_mutex == 0 {
            None
        } else {
            let (x, y) = (processed_block_mutex.x, processed_block_mutex.y);
            let x_min = self.sampling_bounds.min.x + (x * BLOCK_SIZE as Int) as Int;
            let x_max = std::cmp::min(x_min + BLOCK_SIZE as Int, self.sampling_bounds.max.x);
            let y_min = self.sampling_bounds.min.y + (y * BLOCK_SIZE as Int) as Int;
            let y_max = std::cmp::min(y_min + BLOCK_SIZE as Int, self.sampling_bounds.max.y);
            let pixel_area_bounds =
                Bbox2i::new(Point2i::new(x_min, y_min), Point2i::new(x_max, y_max));

            let seed = processed_block_mutex.x
                + self.num_blocks.x
                    * (processed_block_mutex.y + self.num_blocks.y * (*num_rounds_left_mutex));

            *round_blocks_left_mutex -= 1;

            let mut current_direction_mutex = self.current_direction.lock();
            let mut left_steps_mutex = self.left_steps.lock();
            let mut next_max_steps_mutex = self.next_max_steps.lock();

            if *round_blocks_left_mutex != 0 {
                loop {
                    match *current_direction_mutex {
                        BlockDirection::Left => {
                            processed_block_mutex.x -= 1;
                        }
                        BlockDirection::Down => {
                            processed_block_mutex.y += 1;
                        }
                        BlockDirection::Right => {
                            processed_block_mutex.x += 1;
                        }
                        BlockDirection::Up => {
                            processed_block_mutex.y -= 1;
                        }
                    }

                    *left_steps_mutex -= 1;

                    if *left_steps_mutex == 0 {
                        *current_direction_mutex =
                            BlockDirection::from((*current_direction_mutex as isize + 1) % 4);

                        if *current_direction_mutex == BlockDirection::Left as isize
                            || *current_direction_mutex == BlockDirection::Right as isize
                        {
                            *next_max_steps_mutex += 1;
                        }
                        *left_steps_mutex = *next_max_steps_mutex;
                    }

                    if processed_block_mutex.x >= 0
                        && processed_block_mutex.y >= 0
                        && processed_block_mutex.x < self.num_blocks.x
                        && processed_block_mutex.y < self.num_blocks.y
                    {
                        break;
                    }
                }
            } else {
                // In case we finished a round reset the block generator for the next round
                *round_blocks_left_mutex = self.num_blocks.x * self.num_blocks.y;
                *num_rounds_left_mutex -= 1;
                processed_block_mutex.x = self.num_blocks.x / 2;
                processed_block_mutex.y = self.num_blocks.y / 2;
                *current_direction_mutex = BlockDirection::Left;
                *next_max_steps_mutex = 1;
                *left_steps_mutex = 1;
            }

            Some((
                self.next_block(pixel_area_bounds),
                Sampler::Independent(Independent::new(seed as UInt)),
            ))
        }
    }
}

/// Implementation of rayon's parallel variant of the Iterator trait for a FilmBlockGenerator
impl<'a> ParallelIterator for FilmBlockGenerator<'a> {
    type Item = (FilmBlock<'a>, Sampler);

    // fn drive_unindexed<C>(self, consumer: C) -> C::Result
    // where
    //     C: rayon::iter::plumbing::UnindexedConsumer<Self::Item>,
    // {
    //     (0..(self.total_num_blocks))
    //         .into_par_iter()
    //         .map(|_| {
    //             // Ensure thread-safety of the following mutable calls on self
    //             // let num_rounds_left_mutex = self.num_rounds_left.lock().unwrap();
    //             let mut processed_blocks_mutex = self.processed_block.lock();
    //             let mut num_rounds_left_mutex = self.num_rounds_left.lock();

    //             let (x, y) = (processed_blocks_mutex.x, processed_blocks_mutex.y);
    //             let x_min = self.sampling_bounds.min.x + (x * BLOCK_SIZE as Int) as Int;
    //             let x_max = std::cmp::min(x_min + BLOCK_SIZE as Int, self.sampling_bounds.max.x);
    //             let y_min = self.sampling_bounds.min.y + (y * BLOCK_SIZE as Int) as Int;
    //             let y_max = std::cmp::min(y_min + BLOCK_SIZE as Int, self.sampling_bounds.max.y);
    //             let pixel_area_bounds =
    //                 Bbox2i::new(Point2i::new(x_min, y_min), Point2i::new(x_max, y_max));

    //             processed_blocks_mutex.x += 1;
    //             if processed_blocks_mutex.x == self.num_blocks.x {
    //                 processed_blocks_mutex.x = 0;
    //                 processed_blocks_mutex.y += 1;
    //             }
    //             // When reaching the last block reset the processed blocks for the next round
    //             if *processed_blocks_mutex == self.num_blocks - Point2i::new(1, 1) {
    //                 processed_blocks_mutex.x = 0;
    //                 processed_blocks_mutex.y = 0;
    //                 if *num_rounds_left_mutex > 0 {
    //                     *num_rounds_left_mutex -= 1;
    //                 }
    //                 info!(
    //                     "Rendered progression {} of {}",
    //                     self.num_rounds - *num_rounds_left_mutex,
    //                     self.num_rounds
    //                 )
    //             }

    //             let seed = processed_blocks_mutex.x
    //                 + self.num_blocks.x
    //                     * (processed_blocks_mutex.y + self.num_blocks.y * (*num_rounds_left_mutex));

    //             // We can safely drop the lock on the mutex at that point
    //             // drop(num_rounds_left_mutex);
    //             drop(processed_blocks_mutex);

    //             (
    //                 self.next_block(pixel_area_bounds),
    //                 Sampler::Independent(Independent::new(seed as UInt)),
    //             )
    //         })
    //         .drive_unindexed(consumer)
    // }

    fn drive_unindexed<C>(self, consumer: C) -> C::Result
    where
        C: rayon::iter::plumbing::UnindexedConsumer<Self::Item>,
    {
        (0..(self.total_num_blocks))
            .into_par_iter()
            .map(|_| {
                // Ensure thread-safety of the following mutable calls on self
                // let num_rounds_left_mutex = self.num_rounds_left.lock().unwrap();
                let mut num_rounds_left_mutex = self.num_rounds_left.lock();
                let mut processed_block_mutex = self.processed_block.lock();
                let mut round_blocks_left_mutex = self.round_blocks_left.lock();

                let (x, y) = (processed_block_mutex.x, processed_block_mutex.y);
                let x_min = self.sampling_bounds.min.x + (x * BLOCK_SIZE as Int) as Int;
                let x_max = std::cmp::min(x_min + BLOCK_SIZE as Int, self.sampling_bounds.max.x);
                let y_min = self.sampling_bounds.min.y + (y * BLOCK_SIZE as Int) as Int;
                let y_max = std::cmp::min(y_min + BLOCK_SIZE as Int, self.sampling_bounds.max.y);
                let pixel_area_bounds =
                    Bbox2i::new(Point2i::new(x_min, y_min), Point2i::new(x_max, y_max));

                let mut current_direction_mutex = self.current_direction.lock();
                let mut left_steps_mutex = self.left_steps.lock();
                let mut next_max_steps_mutex = self.next_max_steps.lock();

                *round_blocks_left_mutex -= 1;

                if *round_blocks_left_mutex != 0 {
                    loop {
                        match *current_direction_mutex {
                            BlockDirection::Left => {
                                processed_block_mutex.x -= 1;
                            }
                            BlockDirection::Down => {
                                processed_block_mutex.y += 1;
                            }
                            BlockDirection::Right => {
                                processed_block_mutex.x += 1;
                            }
                            BlockDirection::Up => {
                                processed_block_mutex.y -= 1;
                            }
                        }

                        *left_steps_mutex -= 1;

                        if *left_steps_mutex == 0 {
                            *current_direction_mutex =
                                BlockDirection::from((*current_direction_mutex as isize + 1) % 4);

                            if *current_direction_mutex == BlockDirection::Left as isize
                                || *current_direction_mutex == BlockDirection::Right as isize
                            {
                                *next_max_steps_mutex += 1;
                            }
                            *left_steps_mutex = *next_max_steps_mutex;
                        }

                        if processed_block_mutex.x >= 0
                            && processed_block_mutex.y >= 0
                            && processed_block_mutex.x < self.num_blocks.x
                            && processed_block_mutex.y < self.num_blocks.y
                        {
                            break;
                        }
                    }
                } else {
                    // In case we finished a round reset the block generator for the next round
                    *round_blocks_left_mutex = self.num_blocks.x * self.num_blocks.y;
                    *num_rounds_left_mutex -= 1;
                    processed_block_mutex.x = self.num_blocks.x / 2;
                    processed_block_mutex.y = self.num_blocks.y / 2;
                    *current_direction_mutex = BlockDirection::Left;
                    *next_max_steps_mutex = 1;
                    *left_steps_mutex = 1;
                }

                let seed =
                    x + self.num_blocks.x * (y + self.num_blocks.y * (*num_rounds_left_mutex));

                (
                    self.next_block(pixel_area_bounds),
                    Sampler::Independent(Independent::new(seed as UInt)),
                )
            })
            .drive_unindexed(consumer)
    }
}
