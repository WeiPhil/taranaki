use super::MediumInterface;
use crate::{
    base::{spectrum::Spectrum, vector::Color3f},
    gen_struct_config,
    phases::{isotropic::IsotropicConfig, PhaseFunction, PhaseFunctionConfig},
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
pub struct Homogeneous {
    mu_a: Spectrum,
    mu_s: Spectrum,
    mu_t: Spectrum,
    inv_mu_t: Spectrum,
    phase_function: PhaseFunction,
}

gen_struct_config!(HomogeneousConfig for Homogeneous, {
    mu_a: Color3f where "default_mu_a" = Color3f::zeros(),
    mu_s: Color3f where "default_mu_s" = Color3f::new(1.0,1.0,1.0),
    phase_function : PhaseFunctionConfig where "default_phase_function" = PhaseFunctionConfig::Isotropic(IsotropicConfig::default())
});

impl Homogeneous {
    /// Constructs a homogeneous medium from a given configuration
    pub fn new(config: HomogeneousConfig) -> Self {
        #[cfg(feature = "spectral")]
        todo!();
        let mu_a: Spectrum = Spectrum::from_rgb(&config.mu_a);
        let mu_s: Spectrum = Spectrum::from_rgb(&config.mu_s);
        let mu_t = mu_a + mu_s;
        Homogeneous {
            mu_a,
            mu_s,
            mu_t,
            inv_mu_t: 1.0 / mu_t,
            phase_function: config.phase_function.into(),
        }
    }
}

impl MediumInterface for Homogeneous {
    fn phase_function(&self) -> &PhaseFunction {
        &self.phase_function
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

    impl ConfigurableUi for HomogeneousConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::CtxRef,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label("mu_a (absorption)");
                    if ui.color_edit_button_rgb(&mut self.mu_a.data.0[0]).changed() {
                        update_parent = true;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("mu_s (scattering)");
                    if ui.color_edit_button_rgb(&mut self.mu_s.data.0[0]).changed() {
                        update_parent = true;
                    }
                });
            });
            update_parent
        }
    }
}
