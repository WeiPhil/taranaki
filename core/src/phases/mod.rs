pub mod isotropic;

use crate::{
    base::{
        records::{BsdfLobe, BsdfRecord},
        spectrum::Spectrum,
        vector::Vector2f,
        Float,
    },
    bsdfs::BsdfPlugin,
    gen_enum_config,
};
use std::fmt::Debug;

pub use isotropic::*;
#[enum_dispatch(BsdfPlugin)]
#[derive(Debug)]
pub enum PhaseFunction {
    Isotropic(Isotropic),
}

gen_enum_config!(PhaseFunctionConfig for PhaseFunction, {
    Isotropic as "isotropic" : IsotropicConfig,
});
