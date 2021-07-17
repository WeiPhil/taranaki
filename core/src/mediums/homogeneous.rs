use super::{MediumInterface, SampledDistance};
use crate::{
    base::{
        ray::Ray,
        records::MediumRecord,
        spectrum::{Spectrum, SPECTRUM_SAMPLES},
        vector::{Color3f, Point3f},
        Float,
    },
    gen_struct_config,
    mediums::MediumRef,
    phases::{isotropic::IsotropicConfig, PhaseFunction, PhaseFunctionConfig},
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

    /// If we sampled the volume : dist_pdf = p(t) = mu_t*exp(-mu_t*t)
    /// If we did not sample the volume, we handle the interaction at the surface and return
    /// the weighted transmittance : transmittance / P(t>s)
    /// The probability of hitting the surface at distance s is equal to the probability of
    /// sampling a random distance t beyond s which is simply the integral of p(t) from s to inf,
    /// i.e. P(t > s) = T(s)
    fn sample_distance(
        &self,
        ray: &Ray,
        next_surface: &Point3f,
        sampler: &mut Sampler,
    ) -> SampledDistance {
        let distance_to_surface = (next_surface - ray.origin).norm();

        // We have to make a decision which wavelenght/color channel should be sampled
        // We use a simple uniform distribution
        let sampled_channel = sampler.in_range(0..SPECTRUM_SAMPLES);

        let sampled_distance = -(1.0 - sampler.next()).ln() * self.inv_mu_t[sampled_channel];

        let transmittance = (self.mu_t * (-sampled_distance)).exp();

        if sampled_distance < distance_to_surface {
            // We sampled a volume interaction
            // Compute the probabality of the sampled distance p(t)
            let mut dist_volume_pdf = 0.0;

            for channel in 0..SPECTRUM_SAMPLES {
                dist_volume_pdf += self.mu_t[channel] * transmittance[channel];
            }

            dist_volume_pdf /= SPECTRUM_SAMPLES as Float;

            SampledDistance::InMedium(MediumRecord {
                mu_a: self.mu_a,
                mu_s: self.mu_s,
                dist_pdf: dist_volume_pdf,
                pos: ray.at(sampled_distance),
                t: sampled_distance,
                transmittance,
                medium: MediumRef::Homogeneous(self),
            })
        } else {
            // We did not sample the volume
            // Compute the probabality of hitting the surface at `next_surface`
            let mut dist_surface_pdf = 0.0;

            for channel in 0..SPECTRUM_SAMPLES {
                dist_surface_pdf += transmittance[channel];
            }

            dist_surface_pdf /= SPECTRUM_SAMPLES as Float;

            SampledDistance::OnSurface((dist_surface_pdf, transmittance))
        }
    }

    fn eval_transmittance(&self, from: &Point3f, to: &Point3f) -> Spectrum {
        let distance = (to - from).norm();

        (self.mu_t * (-distance)).exp()
    }
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;
    use crate::{
        base::configparsing::{
            ui::{update_on_drag_or_lost_focus, ConfigurableUi},
            TnkiConfigId,
        },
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
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.mu_a.data.0[0][0])
                                .speed(0.01)
                                .prefix("r: "),
                        ),
                        &mut update_parent,
                    );

                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.mu_a.data.0[0][1])
                                .speed(0.01)
                                .prefix("g: "),
                        ),
                        &mut update_parent,
                    );

                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.mu_a.data.0[0][2])
                                .speed(0.01)
                                .prefix("b: "),
                        ),
                        &mut update_parent,
                    );
                });
                ui.horizontal(|ui| {
                    ui.label("mu_s (scattering)");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.mu_s.data.0[0][0])
                                .speed(0.01)
                                .prefix("r: "),
                        ),
                        &mut update_parent,
                    );

                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.mu_s.data.0[0][1])
                                .speed(0.01)
                                .prefix("g: "),
                        ),
                        &mut update_parent,
                    );

                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.mu_s.data.0[0][2])
                                .speed(0.01)
                                .prefix("b: "),
                        ),
                        &mut update_parent,
                    );
                });
                ui.horizontal(|ui| {
                    ui.label("albedo (mu_s / (mu_a+mu_s)");
                    let albedo = self.mu_s.component_div(&(self.mu_s + self.mu_a));
                    let (rect, _response) =
                        ui.allocate_at_least(egui::vec2(30.0, 15.0), egui::Sense::hover());
                    ui.painter().rect(
                        rect,
                        2.0,
                        egui::Rgba::from_rgb(albedo[0], albedo[1], albedo[2]),
                        egui::Stroke::new(1.0, egui::Color32::LIGHT_GRAY),
                    );
                });
            });
            update_parent
        }
    }
}
