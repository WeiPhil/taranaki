use core::panic;
use std::vec;

use crate::base::Float;

use super::{bitmap::Bitmap, color, PI};

pub enum MipMapFilter {
    Nearest,
    Bilinear,
}

type MipLevel = Vec<Vec<Float>>;

pub struct Mipmap {
    mipmaps: Vec<MipLevel>,
}

impl Mipmap {
    pub fn new(bitmap: &Bitmap, for_envmap: bool /*,filtering: MipMapFilter*/) -> Mipmap {
        // TODO : Support arbitrary data in Mipmap not only Float
        let mut width = bitmap.width().next_power_of_two();
        let mut height = bitmap.height().next_power_of_two();

        if width != bitmap.width() || height != bitmap.height() {
            info!("Using the closest upper power of 2 for the mipmap resolution");
            panic!("Only power of two are supported for now");
        }
        // Initialize and fill level 0
        let mut mipmaps: Vec<MipLevel> = vec![vec![vec![0.0; height]; width]];

        // We store mipmaps in column major
        for y in 0..bitmap.height() {
            for x in 0..bitmap.width() {
                if for_envmap {
                    let lum = color::rgb_to_lum(bitmap.at(x, y));
                    let sin_theta = (PI * (y as Float + 0.5) / height as Float).sin();
                    mipmaps[0][x][y] = lum * sin_theta;
                } else {
                    // TODO : Support arbitrary data in Mipmap not only Float
                    mipmaps[0][x][y] = color::rgb_to_lum(bitmap.at(x, y));
                }
            }
        }

        let mut mip_level = 0;
        // reduce until reaching a 1 x N or N x 1 image
        loop {
            if width == 1 || height == 1 {
                break;
            }
            mip_level += 1;
            // Compute next level size
            width /= 2;
            height /= 2;
            // Reserve space for next level and compute new mipmap
            let mut mipmap = vec![vec![0.0; height]; width];
            for y in 0..height {
                for x in 0..width {
                    mipmap[x][y] = 0.25
                        * (mipmaps[mip_level - 1][2 * x][2 * y]
                            + mipmaps[mip_level - 1][2 * x + 1][2 * y]
                            + mipmaps[mip_level - 1][2 * x][2 * y + 1]
                            + mipmaps[mip_level - 1][2 * x + 1][2 * y + 1]);
                }
            }
            // Move the mipmap to the array of mipmaps
            mipmaps.push(mipmap);
        }

        Mipmap { mipmaps }
    }

    #[inline]
    pub fn lookup(&self, x: usize, y: usize, level: usize) -> Float {
        self.mipmaps[level][x][y]
    }

    /// Returns the mipmap at the given level, 0 being the highest resolution
    #[inline]
    pub fn mip_at(&self, level: usize) -> &MipLevel {
        &self.mipmaps[level]
    }

    /// Returns the width at the given level of the mipmap
    #[inline]
    pub fn width_at(&self, level: usize) -> usize {
        self.mipmaps[level].len()
    }

    /// Returns the height at the given level of the mipmap
    #[inline]
    pub fn height_at(&self, level: usize) -> usize {
        self.mipmaps[level][0].len()
    }

    /// Returns the number of levels the mipmap has
    #[inline]
    pub fn levels(&self) -> usize {
        self.mipmaps.len()
    }
}

#[test]
fn mipmap_construction() {
    use super::bitmap::ImageSourceType;
    use super::vector::Vector2s;
    use std::path::PathBuf;

    // let file = "color_4x1";
    // let file = "color_5x7";
    // let file = "lilienstein_1k";
    // let file_ext = "hdr";
    let file = "neurathen_rock_castle_2k";
    let file_ext = "exr";

    // relative from root/core/
    let filename = PathBuf::from(format!("../data/tests/{}.{}", file, file_ext));

    let bitmap = Bitmap::from_file(&filename, ImageSourceType::Auto);

    let mipmap = Mipmap::new(&bitmap, true);

    let mut row_major_mip;
    for (level, mip) in mipmap.mipmaps.into_iter().enumerate() {
        let res = Vector2s::new(mip.len(), mip[0].len());
        // transform column major to row major
        row_major_mip = vec![0.0; res.x * res.y];
        for x in 0..res.x {
            for y in 0..res.y {
                row_major_mip[res.x * y + x] = mip[x][y];
            }
        }

        Bitmap::new_grayscale(row_major_mip.clone(), res).write(&PathBuf::from(format!(
            "../data/tests/tmp/{}_level_{}.exr",
            file, level
        )));

        // We also write a normalized version of level 0 to disk
        if level == 0 {
            let sum: Float = row_major_mip.iter().sum();
            let normalization = 1.0 / sum;
            row_major_mip
                .iter_mut()
                .for_each(|val| *val *= normalization);

            Bitmap::new_grayscale(row_major_mip, res).write(&PathBuf::from(format!(
                "../data/tests/tmp/{}_normalized_lum.exr",
                file,
            )));
        }
    }
}

#[test]
fn level_normalization() {
    use super::bitmap::ImageSourceType;
    use super::vector::Vector2s;
    use approx::abs_diff_eq;
    use std::path::PathBuf;

    // let file = "color_5x3";
    // let file = "color_5x7";
    let file = "lilienstein_1k";
    let file_ext = "hdr";
    // let file = "neurathen_rock_castle_2k";
    // let file_ext = "exr";

    // relative from root/core/
    let filename = PathBuf::from(format!("../data/tests/{}.{}", file, file_ext));

    let bitmap = Bitmap::from_file(&filename, ImageSourceType::Auto);

    let mipmap = Mipmap::new(&bitmap, true);

    let levels = mipmap.levels();

    let mut asserts = 0;
    for mip in mipmap.mipmaps.into_iter() {
        let normalization = 1.0 / mip.iter().flatten().sum::<Float>();
        let res = Vector2s::new(mip.len(), mip[0].len());

        // transform column major to row major
        let mut total_prob = 0.0;
        for x in 0..res.x {
            for y in 0..res.y {
                total_prob += normalization * mip[x][y];
            }
        }
        if !abs_diff_eq!(total_prob, 1.0, epsilon = 1e-3) {
            println!("total = {}", total_prob);
        } else {
            asserts += 1;
        }
    }
    assert_eq!(asserts, levels);
}
