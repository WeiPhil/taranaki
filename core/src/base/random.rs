use std::{cell::UnsafeCell, rc::Rc};

/// Some utility functions including random number generation
use rand::{
    distributions::{
        uniform::{SampleRange, SampleUniform},
        Distribution, Standard,
    },
    RngCore,
};
use rand::{Rng, SeedableRng};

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
    pub fn in_range<T, R>(&mut self, range: R) -> T
    where
        T: SampleUniform,
        R: SampleRange<T>,
    {
        self.rng_gen.gen_range::<T, R>(range)
    }
}

impl Default for Pcg32 {
    fn default() -> Self {
        Self::new()
    }
}

thread_local!(
    static THREAD_RNG_KEY: Rc<UnsafeCell<rand_pcg::Pcg32>> = {
        let rng = rand_pcg::Pcg32::seed_from_u64(0);
        Rc::new(UnsafeCell::new(rng))
    }
);

pub struct ThreadPcg32 {
    rng_gen: Rc<UnsafeCell<rand_pcg::Pcg32>>,
}

pub fn pcg32_thread_rng() -> ThreadPcg32 {
    ThreadPcg32 {
        rng_gen: THREAD_RNG_KEY.with(|rng| rng.clone()),
    }
}
impl RngCore for ThreadPcg32 {
    fn next_u32(&mut self) -> u32 {
        unsafe { (*self.rng_gen.get()).next_u32() }
    }

    fn next_u64(&mut self) -> u64 {
        unsafe { (*self.rng_gen.get()).next_u64() }
    }

    fn fill_bytes(&mut self, dest: &mut [u8]) {
        unsafe { (*self.rng_gen.get()).fill_bytes(dest) }
    }

    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), rand::Error> {
        unsafe { (*self.rng_gen.get()).try_fill_bytes(dest) }
    }
}
