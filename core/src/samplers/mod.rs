pub mod independent;

pub use self::independent::Independent;

use crate::utils::{vector::*, Float};
use std::fmt::Display;

/// A generic Bsdf enum to store concrete types that implement the BsdfPlugin trait
#[derive(Debug)]
pub enum Sampler {
    Independent(Independent),
}

pub trait SamplerPlugin {
    /// Samples a uniform random number in [0,1) from the underlying sampler
    fn next(&mut self) -> Float;

    /// Samples a vector of two uniform random number in [0,1) from the underlying sampler
    fn next_2d(&mut self) -> Vector2f;

    /// Sample an integer in the range [min,max)
    fn in_range(&mut self, min: usize, max: usize) -> usize;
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
}
