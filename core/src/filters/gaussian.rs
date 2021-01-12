use super::RecFilterPlugin;
use crate::{gen_struct_config, utils::Float};
use std::fmt::Display;

/**
 *  This implements a gaussian filter. This is a very commonly used filter as it is quite robust to aliasing.
 *  As a result of the filtering, the image gets slightly blurred and usually perceived as more pleasing.   
 */
#[derive(Debug, Clone)]
pub struct Gaussian {
    /// Radius (in pixels) of the gaussian filter
    radius: Float,
    /// Standard deviation of the gaussian
    std_dev: Float,
}

gen_struct_config!(GaussianConfig for Gaussian, {
    radius: Float where "default_radius" = 2.0,
    std_dev: Float where "default_std_dev" = 0.5
});

impl Gaussian {
    /// Constructs a gaussian filter with custom radius standard deviation 0.5
    pub fn new(config: GaussianConfig) -> Self {
        Gaussian {
            radius: config.radius,
            std_dev: config.std_dev,
        }
    }

    /// Returns the standard deviation of the filter
    pub fn std_dev(&self) -> Float {
        self.std_dev
    }
}

impl RecFilterPlugin for Gaussian {
    /// Evaluate a 1d gaussian filter centered at 0
    fn eval(&self, d: Float) -> Float {
        let alpha = -1.0 / (2.0 * self.std_dev * self.std_dev);
        (alpha * d * d).exp() - (alpha * self.radius * self.radius).exp().max(0.0)
    }

    /// Returns the radius of the filter
    fn radius(&self) -> Float {
        self.radius
    }
}

/// Printing Mean
impl Display for Gaussian {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "MeanFilter [ radius = {} ]", self.radius)
    }
}
