pub mod isotropic;

use std::fmt::Display;

pub use isotropic::Isotropic;
#[derive(Debug)]
pub enum PhaseFunction {
    Isotropic(Isotropic),
}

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
