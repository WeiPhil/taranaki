pub mod independent;

pub use self::independent::*;

use crate::{
    gen_enum_config,
    utils::{vector::*, Float, UInt},
};
use std::fmt::Display;

/// A generic Bsdf enum to store concrete types that implement the BsdfPlugin trait
#[derive(Debug)]
pub enum Sampler {
    Independent(Independent),
}

gen_enum_config!(SamplerConfig for Sampler, {
    Independent as "independent" : IndependentConfig,
});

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
    fn clone_with(&self, seed: u64) -> Self;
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

impl SamplerPlugin for Sampler {
    fn next(&mut self) -> Float {
        match self {
            Sampler::Independent(sampler) => sampler.next(),
        }
    }

    fn next_2d(&mut self) -> Vector2f {
        match self {
            Sampler::Independent(sampler) => sampler.next_2d(),
        }
    }

    fn in_range(&mut self, min: usize, max: usize) -> usize {
        match self {
            Sampler::Independent(sampler) => sampler.in_range(min, max),
        }
    }

    fn sample_count(&self) -> UInt {
        match self {
            Sampler::Independent(sampler) => sampler.sample_count(),
        }
    }

    fn clone_with(&self, seed: u64) -> Self {
        match self {
            Sampler::Independent(sampler) => Sampler::Independent(sampler.clone_with(seed)),
        }
    }
}
