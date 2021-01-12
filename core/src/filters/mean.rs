use super::RecFilterPlugin;
use crate::{gen_struct_config, utils::Float};
use std::fmt::Display;

/**
 *  This implements the simplest possible reconstruction filter : a mean filter, aka box filter.
 *  It usually gives very poor results as it occupies infinite bandwith in the frequency domain.
 *  It can thus create significant aliasing and banding issues.
 *  However it can serve as a good baseline for comparing with other filters and
 *  is computationally very efficient when limiting it's radius to a pixel (i.e radius = 0.5).
 */
#[derive(Debug, Clone)]
pub struct Mean {
    radius: Float,
}

gen_struct_config!(MeanConfig for Mean, {
    radius: Float where "default_radius" = 0.5
});

impl Mean {
    /// Constructs a box filter with the given radius (in pixels)
    pub fn new(config: MeanConfig) -> Self {
        Mean {
            radius: config.radius,
        }
    }
}

impl RecFilterPlugin for Mean {
    /// Evaluate the mean filter (box filter). Every sample is equally weighted.
    #[inline(always)]
    fn eval(&self, _d: Float) -> Float {
        1.0
    }

    /// Returns the radius of the filter
    fn radius(&self) -> Float {
        self.radius
    }
}

/// Printing Mean
impl Display for Mean {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "MeanFilter [ radius = {} ]", self.radius)
    }
}
