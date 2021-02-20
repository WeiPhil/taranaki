#![feature(get_mut_unchecked)]

extern crate exr;
extern crate image;
#[macro_use]
extern crate log;
extern crate nalgebra as na;
#[macro_use]
extern crate paste;
#[macro_use]
extern crate enum_dispatch;
extern crate rand;
extern crate rand_pcg;
extern crate rayon;
extern crate serde;
extern crate spin;
extern crate superslice;
extern crate tobj;
extern crate toml;
#[macro_use]
extern crate bitflags;
extern crate lazy_static;
extern crate statrs;

pub mod base;
pub mod bsdfs;
pub mod emitters;
pub mod film;
pub mod filters;
pub mod integrators;
pub mod kdtree;
pub mod lighthierarchy;
pub mod mediums;
pub mod parser;
pub mod phases;
pub mod renderer;
pub mod samplers;
pub mod scene;
pub mod sensors;
pub mod shapes;
pub mod textures;

// Make sure incompatible features have not been activated
#[cfg(all(feature = "rgb", feature = "spectral"))]
compile_error!("Only one of the `rgb` or `spectral` feature can be used at a tiem");
