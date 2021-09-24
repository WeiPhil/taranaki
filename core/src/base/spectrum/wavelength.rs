use std::ops::{Deref, DerefMut};

use crate::base::Float;

pub const MIN_WAVELENGTH: Float = 380.0;
pub const MAX_WAVELENGTH: Float = 720.0;

#[derive(Clone, Debug)]
pub struct Wavelengths(Vec<Float>);

impl Deref for Wavelengths {
    type Target = Vec<Float>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Wavelengths {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl Wavelengths {
    /// Samples a wavelength between MIN_WAVELENGTH and MAX_WAVELENGTH uniformly given a random sample in [0,1)
    pub fn sample_wavelengths(sample: Float) -> Wavelengths {
        let wavelength = (MAX_WAVELENGTH - MIN_WAVELENGTH) * sample + MIN_WAVELENGTH;
        Wavelengths(vec![wavelength])
    }
    pub fn pdf_wavelengths(&self) -> Float {
        todo!()
    }
}
