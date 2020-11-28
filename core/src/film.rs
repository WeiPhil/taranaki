use crate::{
    bbox::Bbox2i,
    bbox::{Bbox2f, Bbox2u},
    filters::RecFilter,
    utils::vector::Color3f,
    utils::vector::Point2i,
    utils::{
        vector::Point2u,
        vector::{Point2f, Vector2f, Vector2i, Vector2u},
        Float, Int, UInt,
    },
};

#[derive(Default, Clone)]
pub struct Pixel {
    pub value: Color3f,
    pub filter_weights: Float,
}

pub struct Film {
    pub resolution: Vector2u,
    pub cropped_res: Vector2u,
    pub inv_resolution: Vector2f,
    /// The bounds of the resulting image
    pub bounds: Bbox2i,
    /// The bounds in which the image has to be sampled
    pub sampling_bounds: Bbox2i,
    /// The splatted values
    pub pixels: Vec<Pixel>,
    pub _filename: String,
    pub filter: RecFilter,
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

        let sampling_bounds = Film::sampling_bounds(&bounds, rec_filter.radius);

        Film {
            resolution,
            inv_resolution: Vector2f::new(1.0 / resolution.x as Float, 1.0 / resolution.y as Float),
            cropped_res: cropped_res,
            bounds: bounds,
            sampling_bounds: sampling_bounds,
            pixels: vec![Pixel::default(); (cropped_res.x * cropped_res.y) as usize],
            _filename,
            filter: rec_filter,
        }
    }

    /// Given an area of pixels that have to be sampled returns a film block with appropriate bounds
    pub fn next_film_block(&self, pixel_area: Bbox2i) -> FilmBlock {
        // Compute discrete pixel bounds to which samples can contribute to (note that this includes )
        let half_pixel = Point2f::new(0.5, 0.5);
        let filter_radius = Point2f::new(self.filter.radius, self.filter.radius);
        let min_bound: Point2f = Point2f::new(pixel_area.min.x as Float, pixel_area.min.y as Float)
            - half_pixel
            - filter_radius;

        let max_bound: Point2f = Point2f::new(pixel_area.max.x as Float, pixel_area.max.y as Float)
            - half_pixel
            + filter_radius;
        let block_bounds = Bbox2i::new(
            Point2i::new(min_bound.x.ceil() as Int, min_bound.y.ceil() as Int),
            Point2i::new(max_bound.x.floor() as Int, max_bound.y.floor() as Int)
                + Point2i::new(1, 1),
        );

        // Clip to film bounds
        let clipped_block_bounds = block_bounds.intersect(&self.bounds);

        FilmBlock::new(clipped_block_bounds, pixel_area, self.filter.clone())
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
    pub fn merge_film_block(&mut self, film_block: FilmBlock) {
        let film_block_min_x = film_block.bounds.min.x as usize;
        let film_width = (self.bounds.max.x - self.bounds.min.x) as usize;
        let start_index = (film_block.bounds.min.y as usize) * film_width + film_block_min_x;
        let mut running_index = start_index;

        let mut row_processed = 0;
        for pixel in film_block.data {
            self.pixels[running_index].value += pixel.weighted_radiance_estimate;
            self.pixels[running_index].filter_weights += pixel.filter_weights;

            if row_processed == (film_block.bounds_width - 1) {
                running_index += film_width - film_block.bounds_width + 1;
                row_processed = 0;
            } else {
                running_index += 1;
                row_processed += 1;
            }
        }
    }

    pub fn get_current_image(&self) -> Vec<Color3f> {
        self.pixels
            .iter()
            .map(|p| p.value / p.filter_weights)
            .collect::<Vec<Color3f>>()
    }
}

#[derive(Debug)]
pub struct FilmBlock {
    pub data: Vec<FilmBlockPixel>,
    pub bounds: Bbox2i,
    pub bounds_width: usize,
    pub bounds_height: usize,
    pub pixel_area: Bbox2i,
    pub filter: RecFilter, // filter_table : ..
}

#[derive(Default, Debug, Clone)]
pub struct FilmBlockPixel {
    // Sum of the filter-weighted radiance estimates
    pub weighted_radiance_estimate: Color3f,
    // Sumed filter weights (sums to number of contributions for a box filter)
    pub filter_weights: Float,
    // filter_table : ..
}

impl FilmBlock {
    pub fn new(bounds: Bbox2i, pixel_area: Bbox2i, filter: RecFilter) -> FilmBlock {
        let len = bounds.volume() as usize;

        let bounds_width = (bounds.max.x - bounds.min.x) as usize;
        let bounds_height = (bounds.max.y - bounds.min.y) as usize;
        FilmBlock {
            data: vec![FilmBlockPixel::default(); len], // use unsafe{std::mem::zeroed()} ?
            bounds: bounds,
            bounds_width,
            bounds_height,
            pixel_area,
            filter,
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
        pixel.weighted_radiance_estimate += weighted_radiance_estimate;
        pixel.filter_weights += filter_weight;
    }

    /// Add a contribution to the FilmBlock, Li estimate, sample_weight for realistic cameras (1.0 for thinlens/perspective camera)
    pub fn add_sample(&mut self, pos: Point2f, radiance_estimate: Color3f, sample_weight: Float) {
        // Compute discrete pixel bounds to which samples can contribute to
        let half_pixel = Point2f::new(0.5, 0.5);
        let filter_radius = Point2f::new(self.filter.radius, self.filter.radius);
        let min_bound: Point2f = pos - half_pixel - filter_radius;
        let max_bound: Point2f = pos - half_pixel + filter_radius;

        let block_bounds = Bbox2i::new(
            Point2i::new(min_bound.x.ceil() as Int, min_bound.y.ceil() as Int),
            Point2i::new(max_bound.x.floor() as Int, max_bound.y.floor() as Int)
                + Point2i::new(1, 1),
        );

        // Clip to the block bounds
        let pos_bbox = block_bounds.intersect(&Bbox2i::new(self.bounds.min, self.bounds.max));

        // TODO: Loop over filter support and add sample to pixel arrays
        // TODO: Precompute  and  filter table offsets
        // Update pixel values with filtered sample contribution
        // println!("num_affected : {}", pos_bbox.volume());
        for y in pos_bbox.min.y..pos_bbox.max.y {
            for x in pos_bbox.min.x..pos_bbox.max.x {
                // let pixel = self.pixel(Point2u::new(x, y));
                //  Bruteforce evaluate filter value at pixel (TODO : precompute later)
                let filter_weight = self.filter.eval(x, y);
                let weighted_radiance_estimate = radiance_estimate * sample_weight * filter_weight;
                // println!("Point2i::new(x, y) {}", Point2i::new(x, y));
                self.add_contribution(
                    Point2i::new(x, y),
                    weighted_radiance_estimate,
                    filter_weight,
                );
            }
        }
    }
}

struct FilmBlockGenerator<'a> {
    film: &'a Film,
    blocks_left: (UInt, UInt),
    num_blocks: (UInt, UInt),
}

const BLOCK_SIZE: UInt = 32;

impl<'a> FilmBlockGenerator<'a> {
    pub fn new(film: &'a Film) -> FilmBlockGenerator<'a> {
        // Compute number of tiles to use for parallel rendering
        let sampling_extent = film.sampling_bounds.extent();

        let num_blocks = (
            (sampling_extent.x as UInt + BLOCK_SIZE - 1) / BLOCK_SIZE,
            (sampling_extent.y as UInt + BLOCK_SIZE - 1) / BLOCK_SIZE,
        );

        FilmBlockGenerator {
            film,
            blocks_left: num_blocks,
            num_blocks,
        }
    }
}

impl<'a> Iterator for FilmBlockGenerator<'a> {
    type Item = FilmBlock;
    fn next(&mut self) -> Option<FilmBlock> {
        let result = match self.blocks_left {
            (0, 0) => None,
            (x, 0) => {
                let x_min = self.film.sampling_bounds.min.x + (x * BLOCK_SIZE) as Int;
                let x_max =
                    std::cmp::min(x_min + BLOCK_SIZE as Int, self.film.sampling_bounds.max.x);
                let y_min = self.film.sampling_bounds.min.y;
                let y_max =
                    std::cmp::min(y_min + BLOCK_SIZE as Int, self.film.sampling_bounds.max.y);
                let pixel_area_bounds =
                    Bbox2i::new(Point2i::new(x_min, y_min), Point2i::new(x_max, y_max));

                self.blocks_left.0 -= 1;

                Some(self.film.next_film_block(pixel_area_bounds))
            }
            (0, y) => {
                let x_min = self.film.sampling_bounds.min.x;
                let x_max =
                    std::cmp::min(x_min + BLOCK_SIZE as Int, self.film.sampling_bounds.max.x);
                let y_min = self.film.sampling_bounds.min.y + (y * BLOCK_SIZE) as Int;
                let y_max =
                    std::cmp::min(y_min + BLOCK_SIZE as Int, self.film.sampling_bounds.max.y);
                let pixel_area_bounds =
                    Bbox2i::new(Point2i::new(x_min, y_min), Point2i::new(x_max, y_max));

                self.blocks_left.1 -= 1;
                self.blocks_left.0 = self.num_blocks.0;

                Some(self.film.next_film_block(pixel_area_bounds))
            }
            (x, y) => {
                let x_min = self.film.sampling_bounds.min.x + (x * BLOCK_SIZE) as Int;
                let x_max =
                    std::cmp::min(x_min + BLOCK_SIZE as Int, self.film.sampling_bounds.max.x);
                let y_min = self.film.sampling_bounds.min.y + (y * BLOCK_SIZE) as Int;
                let y_max =
                    std::cmp::min(y_min + BLOCK_SIZE as Int, self.film.sampling_bounds.max.y);
                let pixel_area_bounds =
                    Bbox2i::new(Point2i::new(x_min, y_min), Point2i::new(x_max, y_max));

                self.blocks_left.0 -= 1;

                Some(self.film.next_film_block(pixel_area_bounds))
            }
        };
        println!("self.blocks_left {:?}", self.blocks_left);

        result
    }
}
