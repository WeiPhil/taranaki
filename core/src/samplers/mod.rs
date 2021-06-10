pub mod independent;

pub use self::independent::*;

use crate::{
    base::{vector::*, Float},
    gen_enum_config,
};
use std::{fmt::Debug, ops::Range};

/// A generic Bsdf enum to store concrete types that implement the BsdfPlugin trait
#[enum_dispatch(SamplerPlugin)]
#[derive(Clone, Debug)]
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

    /// Samples a random index in the specified range
    fn in_range(&mut self, range: Range<usize>) -> usize;

    /// Returns the configured number of samples per pixels
    fn sample_count(&self) -> usize;

    /// Sets the samples per pixel to the specified value
    fn set_sample_count(&mut self, spp: usize);

    /// Returns the configured samples per pixel
    fn samples_per_progression(&self) -> usize;

    /// Sets the samples per pixel to the specified value
    fn set_samples_per_progression(&mut self, samples_per_progression: usize);

    /// Returns a clone of that sampler with a specific seed
    fn clone_with(&self, seed: u64) -> Sampler;
}
