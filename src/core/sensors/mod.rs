pub mod perspective;
pub mod thinlens;

pub use perspective::Perspective;
pub use thinlens::Thinlens;

use crate::core::ray::Ray;
use crate::utils::{random::PCG32, Float};

use std::fmt::Display;

pub enum Sensor {
    Perspective(Perspective),
    Thinlens(Thinlens),
}

impl Display for Sensor {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "{}",
            match self {
                Sensor::Perspective(sensor) => sensor.to_string(),
                Sensor::Thinlens(sensor) => sensor.to_string(),
            }
        )
    }
}

pub trait SensorPlugin {
    // Returns the scattered ray on this material if any with the attenuation
    fn get_ray(&self, s: Float, t: Float, rng: &mut PCG32) -> Ray;
}

impl SensorPlugin for Sensor {
    #[inline(always)]
    fn get_ray(&self, s: Float, t: Float, rng: &mut PCG32) -> Ray {
        match self {
            Sensor::Perspective(sensor) => sensor.get_ray(s, t, rng),
            Sensor::Thinlens(sensor) => sensor.get_ray(s, t, rng),
        }
    }
}
