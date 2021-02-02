use super::{BsdfPlugin, BsdfRecord};

use crate::{
    gen_struct_config,
    records::BsdfComponent,
    utils::{vector::*, Float},
};
use std::fmt::Debug;
pub struct Conductor {
    eta: Color3f,
    kappa: Color3f,
}

gen_struct_config!(ConductorConfig for Conductor, {
    /// Index of refraction
    eta : Color3f where "default_eta" = Color3f::new(1.0,1.0,1.0),
    /// Absorption coefficient
    kappa : Color3f where "default_kappa" = Color3f::new(0.0,0.0,0.0),
});

impl Conductor {
    pub fn new(config: ConductorConfig) -> Conductor {
        Conductor {
            eta: config.eta,
            kappa: config.kappa,
        }
    }
}

impl BsdfPlugin for Conductor {
    fn sample(&self, _bsdf_rec: &mut BsdfRecord, _sample: Vector2f) -> Color3f {
        todo!()
    }

    fn eval(&self, _bsdf_rec: &BsdfRecord) -> Color3f {
        todo!()
    }

    fn pdf(&self, _bsdf_rec: &BsdfRecord) -> Float {
        todo!()
    }

    fn sample_and_pdf(&self, _bsdf_rec: &mut BsdfRecord, _sample: Vector2f) -> (Color3f, Float) {
        todo!()
    }

    fn components(&self) -> BsdfComponent {
        BsdfComponent::DIRAC_REFLECTION
    }
}

impl Debug for Conductor {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "Conductor [ eta : {} , kappa : {}]",
            self.eta, self.kappa
        )
    }
}
