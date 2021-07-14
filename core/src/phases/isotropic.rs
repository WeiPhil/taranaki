use super::PhaseFunctionInterface;
use crate::{
    base::{
        configparsing::TnkiConfigId,
        records::{Measure, PhaseRecord},
        warp, Float,
    },
    gen_struct_config,
    samplers::{Sampler, SamplerInterface},
};
use std::fmt::Debug;

/**
 *  The particles of a homogeneous can be defined by their total density rho (m^-3) and their
 *  cross-sectional areas sigma_s and sigma_a for absorbing and scattering particles respectively.
 *  By assuming statistically independent particle positions we can also model the correpsonding
 *  absorption coefficient mu_a and scattering coeffecient mu_s as the product of the particle density
 *  and the corresponding cross-sectional area. Together, they define the extinction
 *  coefficient mu_t defined as mu_t = mu_a + mu_t.
 */
#[derive(Clone, Debug)]
pub struct Isotropic {
    /// A unique id in sync with the associated configuration
    config_id: TnkiConfigId,
}

gen_struct_config!(IsotropicConfig for Isotropic);

impl Isotropic {
    /// Constructs an isotropic phase function
    pub fn new(config: IsotropicConfig) -> Self {
        Isotropic {
            config_id: config.id,
        }
    }
}

impl PhaseFunctionInterface for Isotropic {
    fn sample(&self, phase_rec: &mut PhaseRecord, sampler: &mut Sampler) -> Float {
        phase_rec.wo = Some(warp::square_to_uniform_sphere(sampler.next_2d()));

        warp::square_to_uniform_sphere_pdf();
        1.0
    }

    fn eval(&self, phase_rec: &PhaseRecord) -> Float {
        if phase_rec.measure != Measure::SolidAngle {
            return 0.0;
        }
        warp::square_to_uniform_sphere_pdf()
    }

    fn pdf(&self, phase_rec: &PhaseRecord) -> Float {
        if phase_rec.measure != Measure::SolidAngle {
            return 0.0;
        }
        warp::square_to_uniform_sphere_pdf()
    }

    fn sample_and_pdf(&self, phase_rec: &mut PhaseRecord, sampler: &mut Sampler) -> (Float, Float) {
        phase_rec.wo = Some(warp::square_to_uniform_sphere(sampler.next_2d()));

        (1.0, warp::square_to_uniform_sphere_pdf())
    }

    fn config_id(&self) -> TnkiConfigId {
        self.config_id
    }
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;
    use crate::{
        base::configparsing::{ui::ConfigurableUi, TnkiConfigId},
        scene::SceneEdit,
    };
    use std::collections::HashMap;

    impl ConfigurableUi for IsotropicConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::CtxRef,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            ui.label("no parameters");
            false
        }
    }
}
