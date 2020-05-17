/// Some utility functions including random number generation
// prepare a deterministic generator:
extern crate rand;
extern crate rand_pcg;

use rand::{Rng, SeedableRng};

use rand::distributions::{Distribution, Standard};

use super::vector::Vector3f;

pub struct PCG32 {
    rng_gen: rand_pcg::Pcg32,
}

impl PCG32 {
    /// Creates a PCG32 random number generator seeded with 0
    pub fn new() -> PCG32 {
        PCG32 {
            rng_gen: rand_pcg::Pcg32::seed_from_u64(0),
        }
    }

    /// Creates a PCG32 random number generator from a specific seed
    pub fn from(seed: u64) -> PCG32 {
        PCG32 {
            rng_gen: rand_pcg::Pcg32::seed_from_u64(seed),
        }
    }

    /// Returns the next random number from the generator
    pub fn next<T>(&mut self) -> T
    where
        Standard: Distribution<T>,
    {
        self.rng_gen.gen::<T>()
    }
}

/// Allow `Vec3` to be produced by `Rng::gen`.
///
/// The resulting vector has each component in the half-open range `[0,1)`. Note
/// that this is *not* a unit vector.
impl rand::distributions::Distribution<Vector3f> for rand::distributions::Standard {
    #[inline]
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> Vector3f {
        Vector3f(rng.gen(), rng.gen(), rng.gen())
    }
}

#[test]
fn random() {
    use crate::core::vector::Vector3f;

    let mut pcg32 = PCG32::new();
    println!("Random Vector3f: {}", pcg32.next::<Vector3f>());

    // either annotate the type
    let vec: Vector3f = pcg32.next();
    println!("Random Vector3f: {}", vec);
    // or explicitely add it to the next function
    println!("Random Vector3f: {}", pcg32.next::<Vector3f>());
}
