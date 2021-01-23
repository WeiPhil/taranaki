pub mod gaussian;
pub mod mean;

use crate::{gen_enum_config, utils::Float};

use self::{gaussian::*, mean::*};

#[enum_dispatch(RecFilterPlugin)]
#[derive(Debug, Clone)]
pub enum RecFilter {
    Mean(Mean),
    Gaussian(Gaussian),
}

gen_enum_config!(RecFilterConfig for RecFilter, {
    Mean as "mean" : MeanConfig,
    Gaussian as "gaussian" : GaussianConfig,
});

#[enum_dispatch]
pub trait RecFilterPlugin {
    /**
     * Assuming separable and radially symmetric filters evaluate
     * the filter at a distance d from a pixel's coordinate (x or y)
     */
    fn eval(&self, d: Float) -> Float;

    /// Returns the radius of the underlying filter
    fn radius(&self) -> Float;
}
