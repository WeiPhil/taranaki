pub mod perspective;
pub mod thinlens;

pub use perspective::*;
use std::sync::Arc;
pub use thinlens::*;

use crate::{base::ray::Ray, samplers::Sampler};
use crate::{base::vector::Point2f, film::Film, gen_enum_config};

/// A generic Sensor enum to store concrete types that implement the SensorPlugin trait
#[enum_dispatch(SensorPlugin)]
#[derive(Debug, Clone)]
pub enum Sensor {
    Perspective(Perspective),
    Thinlens(Thinlens),
}

gen_enum_config!(SensorConfig for Sensor, {
    Perspective as "perspective" : PerspectiveConfig,
    Thinlens as "thinlens" : ThinlensConfig,
});

#[enum_dispatch]
pub trait SensorPlugin {
    /// Samples a ray from the sensor
    fn sample_ray(&self, sample_pos: Point2f, sampler: &mut Sampler) -> Ray;

    /// Returns an atomic reference to the film
    fn film(&self) -> Arc<Film>;
}
