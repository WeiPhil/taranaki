pub mod isotropic;

use crate::{
    bsdfs::{BsdfPlugin, BsdfRecord},
    gen_enum_config,
    utils::{
        vector::{Color3f, Vector2f},
        Float,
    },
};
use std::fmt::Display;

pub use isotropic::*;
#[enum_dispatch(BsdfPlugin)]
#[derive(Debug)]
pub enum PhaseFunction {
    Isotropic(Isotropic),
}

gen_enum_config!(PhaseFunctionConfig for PhaseFunction, {
    Isotropic as "isotropic" : IsotropicConfig,
});

impl Display for PhaseFunction {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "{}",
            match self {
                PhaseFunction::Isotropic(phase) => phase.to_string(),
            }
        )
    }
}
