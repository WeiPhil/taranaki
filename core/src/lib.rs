#[macro_use]
extern crate log;
#[macro_use]
extern crate paste;
#[macro_use]
extern crate enum_dispatch;
#[macro_use]
extern crate bitflags;

extern crate exr;
extern crate image;
extern crate lazy_static;
extern crate nalgebra as na;
extern crate rand;
extern crate rand_pcg;
extern crate rayon;
extern crate serde;
extern crate spin;
extern crate tobj;
extern crate toml;

pub mod accel;
pub mod base;
#[macro_use]
pub mod bsdfs;
pub mod emitters;
pub mod film;
pub mod filters;
pub mod integrators;
pub mod lighthierarchy;
pub mod measured;
pub mod mediums;
pub mod phases;
pub mod renderjob;
pub mod samplers;
pub mod scene;
pub mod sceneparser;
pub mod sensors;
pub mod shapes;
pub mod textures;

// Make sure incompatible features have not been activated
#[cfg(all(feature = "rgb", feature = "spectral"))]
compile_error!("Only one of the `rgb` or `spectral` feature can be used at a time");

#[cfg(not(any(feature = "rgb", feature = "spectral")))]
compile_error!("Either the `rgb` or `spectral` feature must be enabled");
