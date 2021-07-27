use super::{MediumInterface, SampledDistance};
use crate::{
    base::{
        configparsing::variants::texture_or_reflectance_spectrum,
        ray::Ray,
        records::{ItsRecord, MediumRecord},
        spectrum::{rgb::RgbSpectrum, Spectrum, INV_SPECTRUM_SAMPLES, SPECTRUM_SAMPLES},
        vector::{Color3f, Point3f},
    },
    gen_struct_config,
    mediums::MediumRef,
    phases::{isotropic::IsotropicConfig, PhaseFunction, PhaseFunctionConfig},
    samplers::{Sampler, SamplerInterface},
    textures::TextureConfig,
    textures::{Texture, TextureInterface},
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
    mu_a: Texture,
    mu_s: Texture,
    phase_function: PhaseFunction,
}

gen_struct_config!(HomogeneousConfig for Homogeneous, {
    #[serde(deserialize_with = "texture_or_reflectance_spectrum")]
    mu_a: TextureConfig where "default_mu_a" = TextureConfig::from(RgbSpectrum::Reflectance{ rgb : Color3f::zeros()}),
    #[serde(deserialize_with = "texture_or_reflectance_spectrum")]
    mu_s: TextureConfig where "default_mu_s" = TextureConfig::from(RgbSpectrum::Reflectance{ rgb : Color3f::repeat(1.0)}),
    phase_function : PhaseFunctionConfig where "default_phase_function" = PhaseFunctionConfig::Isotropic(IsotropicConfig::default())
});

impl Homogeneous {
    /// Constructs a homogeneous medium from a given configuration
    pub fn new(config: HomogeneousConfig) -> Self {
        Homogeneous {
            mu_a: config.mu_a.into(),
            mu_s: config.mu_s.into(),
            phase_function: config.phase_function.into(),
        }
    }
}

impl MediumInterface for Homogeneous {
    fn phase_function(&self) -> &PhaseFunction {
        &self.phase_function
    }

    fn phase_function_mut(&mut self) -> &mut PhaseFunction {
        &mut self.phase_function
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
        medium_entry_its: &ItsRecord,
    ) -> SampledDistance {
        let distance_to_surface = (next_surface - ray.origin).norm();

        // We have to make a decision which wavelenght/color channel should be sampled
        // We use a simple uniform distribution
        let sampled_channel = sampler.in_range(0..SPECTRUM_SAMPLES);
        let mu_a = self.mu_a.eval(&medium_entry_its);
        let mu_s = self.mu_s.eval(&medium_entry_its);
        let mu_t = mu_a + mu_s;

        let sampled_distance = -(1.0 - sampler.next()).ln() * (1.0 / mu_t[sampled_channel]);

        if sampled_distance < distance_to_surface {
            // We sampled a volume interaction
            // Computing the transmittance of the sampled distance
            let transmittance = (-sampled_distance * mu_t).exp();
            // Compute the probabality of the sampled distance p(t)
            let mut dist_volume_pdf = 0.0;

            for channel in 0..SPECTRUM_SAMPLES {
                dist_volume_pdf += mu_t[channel] * transmittance[channel];
            }

            dist_volume_pdf *= INV_SPECTRUM_SAMPLES;

            SampledDistance::InMedium(MediumRecord {
                mu_a,
                mu_s,
                dist_pdf: dist_volume_pdf,
                pos: ray.at(sampled_distance),
                t: sampled_distance,
                transmittance,
                wi: -ray.dir,
                medium: MediumRef::Homogeneous(self),
                #[cfg(feature = "spectral")]
                wavelengths: medium_entry_its.wavelengths.clone(),
            })
        } else {
            // We did not sample the volume
            // Compute the total transmittance to the next surface interaction
            let transmittance = (-distance_to_surface * mu_t).exp();

            // Compute the probabality of hitting the surface at `next_surface`
            let mut dist_surface_pdf = 0.0;

            for channel in 0..SPECTRUM_SAMPLES {
                dist_surface_pdf += transmittance[channel];
            }

            dist_surface_pdf *= INV_SPECTRUM_SAMPLES;
            SampledDistance::OnSurface((dist_surface_pdf, transmittance))
        }
    }

    fn eval_transmittance(
        &self,
        from: &Point3f,
        to: &Point3f,
        medium_entry_its: &ItsRecord,
    ) -> Spectrum {
        let distance = (to - from).norm();
        let mu_t = self.mu_a.eval(&medium_entry_its) + self.mu_s.eval(&medium_entry_its);

        (-distance * mu_t).exp()
    }
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;
    use crate::{
        base::{
            configparsing::{
                ui::{update_on_drag_or_lost_focus, ConfigurableUi},
                TnkiConfigId,
            },
            Float,
        },
        scene::SceneEdit,
    };
    use std::collections::HashMap;

    impl ConfigurableUi for HomogeneousConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            let mut update_rgb = |rgb: &mut Color3f, ui: &mut egui::Ui| {
                update_on_drag_or_lost_focus(
                    ui.add(
                        egui::DragValue::new(&mut rgb[0])
                            .speed(0.01)
                            .clamp_range(Float::EPSILON..=Float::MAX)
                            .prefix("r: "),
                    ),
                    &mut update_parent,
                );

                update_on_drag_or_lost_focus(
                    ui.add(
                        egui::DragValue::new(&mut rgb[1])
                            .speed(0.01)
                            .clamp_range(Float::EPSILON..=Float::MAX)
                            .prefix("g: "),
                    ),
                    &mut update_parent,
                );

                update_on_drag_or_lost_focus(
                    ui.add(
                        egui::DragValue::new(&mut rgb[2])
                            .speed(0.01)
                            .clamp_range(Float::EPSILON..=Float::MAX)
                            .prefix("b: "),
                    ),
                    &mut update_parent,
                );
            };

            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label("mu_a (absorption)");
                    match &mut self.mu_a {
                        TextureConfig::Constant(config) => match &mut config.value {
                            RgbSpectrum::Reflectance { rgb } => update_rgb(rgb, ui),
                            RgbSpectrum::Illuminant { rgb } => update_rgb(rgb, ui),
                        },
                        _ => {
                            ui.label("todo");
                        }
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("mu_s (scattering)");
                    match &mut self.mu_s {
                        TextureConfig::Constant(config) => match &mut config.value {
                            RgbSpectrum::Reflectance { rgb } => update_rgb(rgb, ui),
                            RgbSpectrum::Illuminant { rgb } => update_rgb(rgb, ui),
                        },
                        _ => {
                            ui.label("todo");
                        }
                    }
                });
            });

            ui.group(|ui| {
                ui.colored_label(egui::Color32::from_rgb(100, 150, 250), "\tphase function");
                ui.add_space(-4.0);
                ui.separator();

                if self.phase_function.configurable_ui(ui, ctx, scene_edits) {
                    update_parent = true;
                }
            });

            update_parent
        }
    }
}
