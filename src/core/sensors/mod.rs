pub mod perspective;
pub mod thinlens;

pub use perspective::Perspective;
pub use thinlens::Thinlens;

use crate::core::ray::Ray;
use crate::utils::{vector::Point2f, Float};

pub trait Sensor {
    // Returns the scattered ray on this material if any with the attenuation
    fn get_ray(&self, s: Float, t: Float, sample: Point2f) -> Ray;
}
