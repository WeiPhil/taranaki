/// Some utility functions including random number generation
// prepare a deterministic generator:
extern crate rand;
extern crate rand_pcg;

use rand::{Rng, SeedableRng};

use rand::distributions::{Distribution, Standard};

use super::array::*;

use generic_array::ArrayLength;
use std::ops::{Add, Mul, Sub};

pub struct PCG32 {
    rng_gen: rand_pcg::Pcg64Mcg,
}

impl PCG32 {
    /// Creates a PCG32 random number generator seeded with 0
    pub fn new() -> PCG32 {
        PCG32 {
            rng_gen: rand_pcg::Pcg64Mcg::seed_from_u64(0),
        }
    }

    /// Creates a PCG32 random number generator from a specific seed
    pub fn from(seed: u64) -> PCG32 {
        PCG32 {
            rng_gen: rand_pcg::Pcg64Mcg::seed_from_u64(seed),
        }
    }

    /// Returns the next random number from the generator
    pub fn next<T>(&mut self) -> T
    where
        Standard: Distribution<T>,
    {
        self.rng_gen.gen::<T>()
    }

    /// Returns the next random number from the generator in [min;max)
    pub fn next_in<T>(&mut self, min: T, max: T) -> T
    where
        Standard: Distribution<T>,
        T: Add<Output = T> + Mul<Output = T> + Sub<Output = T> + Copy,
    {
        min + (max - min) * self.rng_gen.gen::<T>()
    }
}

/// Allowing the random generator to directly create arbitrary random arrays of length N
impl<T, N> Distribution<Array<T, N>> for Standard
where
    T: Default + Clone,
    N: ArrayLength<T>,
    Standard: Distribution<T>,
{
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> Array<T, N> {
        let mut rand_array = Array::zero();
        rand_array.iter_mut().for_each(|res| *res = rng.gen());
        rand_array
    }
}

#[test]
fn random() {
    use super::Vector3f;

    let mut pcg32 = PCG32::new();
    println!("Random Vector3f: {}", pcg32.next::<Vector3f>());

    // either annotate the type
    let vec: Vector3f = pcg32.next();
    println!("Random Vector3f: {}", vec);
    // or explicitely add it to the next function
    println!("Random Vector3f: {}", pcg32.next::<Vector3f>());

    // or explicitely add it to the next function
    println!("Random f32 in : {}", pcg32.next_in(-2.0, 0.4));
}
