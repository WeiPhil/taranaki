use super::RecFilterPlugin;
use crate::utils::Float;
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

impl Mean {
    /// Constructs a default box filter with radius 0.5
    pub fn new() -> Self {
        Mean { radius: 0.5 }
    }

    /// Sets the radius of the filter to a user-defined one
    pub fn with_radius(mut self, radius: Float) -> Self {
        self.radius = radius;
        self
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
