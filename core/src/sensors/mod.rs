pub mod perspective;
pub mod thinlens;

pub use perspective::*;
use std::sync::Arc;
pub use thinlens::*;

use crate::{film::Film, gen_enum_config, utils::vector::Point2f};
use crate::{ray::Ray, samplers::Sampler};

use std::fmt::Display;

/// A generic Sensor enum to store concrete types that implement the SensorPlugin trait
pub enum Sensor {
    Perspective(Perspective),
    Thinlens(Thinlens),
}

gen_enum_config!(SensorConfig for Sensor, {
    Perspective as "perspective" : PerspectiveConfig,
    Thinlens as "thinlens" : ThinlensConfig,
});

pub trait SensorPlugin {
    /// Samples a ray from the sensor
    fn sample_ray(&self, sample_pos: Point2f, sampler: &mut Sampler) -> Ray;

    /// Returns an atomic reference to the film
    fn film(&self) -> Arc<Film>;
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

impl SensorPlugin for Sensor {
    fn sample_ray(&self, sample_pos: Point2f, sampler: &mut Sampler) -> Ray {
        match self {
            Sensor::Perspective(sensor) => sensor.sample_ray(sample_pos, sampler),
            Sensor::Thinlens(sensor) => sensor.sample_ray(sample_pos, sampler),
        }
    }

    fn film(&self) -> Arc<Film> {
        match self {
            Sensor::Perspective(sensor) => sensor.film(),
            Sensor::Thinlens(sensor) => sensor.film(),
        }
    }
}
