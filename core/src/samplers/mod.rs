pub mod independent;

pub use self::independent::*;

use crate::{
    gen_enum_config,
    utils::{vector::*, Float, UInt},
};
use std::fmt::Display;

/// A generic Bsdf enum to store concrete types that implement the BsdfPlugin trait
#[enum_dispatch(SamplerPlugin)]
#[derive(Debug)]
pub enum Sampler {
    Independent(Independent),
}

gen_enum_config!(SamplerConfig for Sampler, {
    Independent as "independent" : IndependentConfig,
});

#[enum_dispatch]
pub trait SamplerPlugin {
    /// Samples a uniform random number in [0,1) from the underlying sampler
    fn next(&mut self) -> Float;

    /// Samples a vector of two uniform random number in [0,1) from the underlying sampler
    fn next_2d(&mut self) -> Vector2f;

    /// Sample an integer in the range [min,max)
    fn in_range(&mut self, min: usize, max: usize) -> usize;

    /// Returns the configured number of samples
    fn sample_count(&self) -> UInt;

    /// Returns a clone of that sampler with a specific seed
    fn clone_with(&self, seed: u64) -> Sampler;
}

impl Display for Sampler {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "{}",
            match self {
                Sampler::Independent(bsdf) => bsdf.to_string(),
            }
        )
    }
}
