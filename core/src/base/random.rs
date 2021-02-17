/// Some utility functions including random number generation
use rand::{Rng, SeedableRng};

use rand::distributions::{uniform::SampleUniform, Distribution, Standard};

#[derive(Debug, Clone)]
pub struct Pcg32 {
    rng_gen: rand_pcg::Pcg32,
}

impl Pcg32 {
    /// Creates a PCG32 random number generator seeded with 0
    pub fn new() -> Pcg32 {
        Pcg32 {
            rng_gen: rand_pcg::Pcg32::seed_from_u64(0),
        }
    }

    /// Creates a PCG32 random number generator from a specific seed
    pub fn from(seed: u64) -> Pcg32 {
        Pcg32 {
            rng_gen: rand_pcg::Pcg32::seed_from_u64(seed),
        }
    }

    /// Returns the next random number from the generator
    pub fn gen<T>(&mut self) -> T
    where
        Standard: Distribution<T>,
    {
        self.rng_gen.gen::<T>()
    }

    /// Returns a random number in the given range [start,end)
    pub fn in_range<T>(&mut self, start: T, end: T) -> T
    where
        Standard: Distribution<T>,
        T: SampleUniform,
    {
        self.rng_gen.gen_range::<T, T, T>(start, end)
    }
}

impl Default for Pcg32 {
    fn default() -> Self {
        Self::new()
    }
}

#[test]
fn random() {
    use super::vector::Vector3f;

    let mut pcg32 = Pcg32::new();
    println!("Random Vector3f: {}", pcg32.gen::<Vector3f>());

    // either annotate the type
    let vec: Vector3f = pcg32.gen();
    println!("Random Vector3f: {}", vec);
    // or explicitely add it to the next function
    println!("Random Vector3f: {}", pcg32.gen::<Vector3f>());
}
