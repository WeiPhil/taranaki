pub mod isotropic;

use crate::{
    bsdfs::BsdfPlugin,
    gen_enum_config,
    records::{BsdfComponent, BsdfRecord},
    utils::{
        vector::{Color3f, Vector2f},
        Float,
    },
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
