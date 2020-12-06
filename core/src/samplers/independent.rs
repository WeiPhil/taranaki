use super::SamplerPlugin;
use crate::utils::{random::PCG32, vector::*, Float};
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
}

impl Independent {
    /// Creates a new independent sampler from a seed value
    pub fn new(seed: u64) -> Independent {
        Independent {
            rng: PCG32::from(seed),
            seed,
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
}

/// Printing Diffuse
impl Display for Independent {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "Sampler::Independent [ seed = {} ]", self.seed)
    }
}
