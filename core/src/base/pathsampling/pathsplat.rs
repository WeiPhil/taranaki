use crate::base::{
    spectrum::{Spectrum, Zero},
    vector::{Color3f, Point2f},
    Int,
};

/// Contains a path contribution from a sampling strategy and the screen-space coordinate it corresponds to.
/// The contribution is assumed to be in the XYZ color space already.
pub type PathSplat = (Point2f, Color3f);

/// A structure holding a vector of image-space path contributions
pub struct PathSplatVec {
    // The splats associated with that sample
    splats: Vec<PathSplat>,
    // Combined luminance of all the splats in that sample
    luminance: Spectrum,
    // Number of samples in the vector of splats
    num_samples: Int,
}

impl PathSplatVec {
    pub fn new() -> Self {
        PathSplatVec {
            splats: Vec::new(),
            luminance: Spectrum::zero(),
            num_samples: 0,
        }
    }

    pub fn push(&mut self, splat: PathSplat) {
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
}
