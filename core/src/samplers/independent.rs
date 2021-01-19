use super::{Sampler, SamplerPlugin};
use crate::{
    gen_struct_config,
    utils::{random::PCG32, vector::*, Float, UInt},
};
use std::fmt::Display;

/**
 *  An independent sampler that returns uniformly distributed random numbers in [0,1)
 *  All samples are i.i.d (independent and idemtically distributied). The sampler uses
 *  the PCG32 random number generator.
 */
#[derive(Debug)]
pub struct Independent {
    rng: PCG32,
    seed: u64,
    sample_count: UInt,
}

gen_struct_config!(IndependentConfig for Independent, {
    seed: u64 where "default_seed" = 0,
    sample_count: UInt where "default_sample_count" = 128,
});

impl Independent {
    /// Creates a new independent sampler from a seed value
    pub fn new(config: IndependentConfig) -> Self {
        Independent {
            rng: PCG32::from(config.seed),
            seed: config.seed,
            sample_count: config.sample_count,
        }
    }
}

impl SamplerPlugin for Independent {
    fn next(&mut self) -> Float {
        self.rng.gen::<Float>()
    }

    fn next_2d(&mut self) -> Vector2f {
        self.rng.gen::<Vector2f>()
    }

    fn in_range(&mut self, min: usize, max: usize) -> usize {
        self.rng.in_range(min, max)
    }

    fn sample_count(&self) -> UInt {
        self.sample_count
    }

    fn clone_with(&self, seed: u64) -> Sampler {
        Independent {
            rng: PCG32::from(seed),
            seed,
            sample_count: self.sample_count(),
        }
        .into()
    }
}

/// Printing Diffuse
impl Display for Independent {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "Sampler::Independent [ seed = {} ]", self.seed)
    }
}
