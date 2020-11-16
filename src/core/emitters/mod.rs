pub mod constant;

use super::shapes::ItsRecord;
use crate::utils::vector::*;
pub use constant::Constant as ConstantEmitter;
use std::fmt::Display;

/// A generic Emitter enum to store concrete types that implement the EmitterPlugin trait
#[derive(Debug, Clone)]
pub enum Emitter {
    Constant(ConstantEmitter),
}

pub trait EmitterPlugin {
    // TODO we will later add correct sample_direction and pdf_direction
    fn eval(&self, rec: &ItsRecord) -> Color3f;
}

impl Display for Emitter {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "{}",
            match self {
                Emitter::Constant(emitter) => emitter.to_string(),
            }
        )
    }
}

impl EmitterPlugin for Emitter {
    #[inline(always)]
    fn eval(&self, rec: &ItsRecord) -> Color3f {
        match self {
            Emitter::Constant(emitter) => emitter.eval(rec),
        }
    }
}
