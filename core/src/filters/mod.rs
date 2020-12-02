pub mod gaussian;
pub mod mean;

use std::fmt::Display;

use crate::utils::Float;

use self::{gaussian::Gaussian, mean::Mean};

#[derive(Debug, Clone)]
pub enum RecFilter {
    Mean(Mean),
    Gaussian(Gaussian),
}

pub trait RecFilterPlugin {
    /**
     * Assuming separable and radially symmetric filters evaluate
     * the filter at a distance d from a pixel's coordinate (x or y)
     */
    fn eval(&self, d: Float) -> Float;

    /// Returns the radius of the underlying filter
    fn radius(&self) -> Float;
}

impl RecFilterPlugin for RecFilter {
    fn eval(&self, d: Float) -> Float {
        match self {
            RecFilter::Mean(filter) => filter.eval(d),
            RecFilter::Gaussian(filter) => filter.eval(d),
        }
    }

    fn radius(&self) -> Float {
        match self {
            RecFilter::Mean(filter) => filter.radius(),
            RecFilter::Gaussian(filter) => filter.radius(),
        }
    }
}

impl Display for RecFilter {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "{}",
            match self {
                RecFilter::Mean(filter) => filter.to_string(),
                RecFilter::Gaussian(filter) => filter.to_string(),
            }
        )
    }
}
