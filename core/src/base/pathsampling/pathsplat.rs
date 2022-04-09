use std::ops::Deref;

use crate::base::{
    vector::{Color3f, Point2f},
    Float, ScalarFloat,
};

/// Contains a path contribution from a sampling strategy and the screen-space coordinate it corresponds to.
/// The contribution is assumed to be in the XYZ color space already.
pub struct PathSplat(pub Point2f, pub Color3f);

impl PathSplat {
    pub fn luminance(&self) -> Float {
        self.1.y
    }

    pub fn pixel_pos(&self) -> &Point2f {
        &self.0
    }

    pub fn xyz(&self) -> &Color3f {
        &self.1
    }
}

/// A structure holding a vector of image-space path contributions
pub struct PathSplatVec {
    // The splats associated with that sample
    splats: Vec<PathSplat>,
    // Combined luminance of all the splats in that sample
    luminance: Float,
    // Number of samples in the vector of splats
    num_samples: usize,
}

impl Deref for PathSplatVec {
    type Target = Vec<PathSplat>;

    fn deref(&self) -> &Self::Target {
        &self.splats
    }
}

impl PathSplatVec {
    /// Creates a new vector of path splats
    pub fn new() -> Self {
        PathSplatVec {
            splats: Vec::new(),
            luminance: Float::from(0.0),
            num_samples: 0,
        }
    }

    // Clears the vector of path splats
    pub fn clear(&mut self) {
        self.luminance = Float::from(0.0);
        self.num_samples = 0;
        self.splats.clear();
    }

    /// Return the total luminance of the path splats
    pub fn luminance(&self) -> Float {
        self.luminance
    }

    /// Return the number of samples present in the path splat vector.
    /// Warning : This is not necessarly equal to the size of the path splat vector!
    pub fn num_samples(&self) -> usize {
        self.num_samples
    }

    /// Appends a new path splat to the vector
    pub fn append(&mut self, splat: PathSplat) {
        self.luminance += splat.1.y;
        self.splats.push(splat);
        self.num_samples += 1;
    }

    /// Adds a contribution to the splat at position i
    pub fn add_to(&mut self, i: usize, xyz_value: &Color3f) {
        self.luminance += xyz_value.y;
        self.splats[i].1 += xyz_value;
        self.num_samples += 1;
    }

    /// Return the screen-space position associated with a splat in the vector
    pub fn pos_at(&self, i: usize) -> &Point2f {
        &self.splats[i].0
    }

    /// Return the xyz contribution associated with a splat in the list
    pub fn value_at(&self, i: usize) -> &Color3f {
        &self.splats[i].1
    }

    /// Normalizes all the contributions without changing the luminance field.
    pub fn normalise(&mut self) {
        if self.luminance > 0.0 {
            let inv_lum = 1.0 / self.luminance;

            self.splats
                .iter_mut()
                .for_each(|splat: &mut PathSplat| splat.1 *= inv_lum);
        }
    }
}
