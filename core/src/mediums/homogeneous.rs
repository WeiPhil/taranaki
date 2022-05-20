use super::{MediumInterface, SampledDistance};
use crate::{
    base::{
        bitmap::DataFormat,
        configparsing::variants::texture_or_reflectance_spectrum,
        ray::Ray,
        records::{ItsRecord, MediumRecord},
        spectrum::{Spectrum, SpectrumType, INV_SPECTRUM_SAMPLES, SPECTRUM_SAMPLES},
        vector::{Color3f, Point3f},
        Float,
    },
    gen_struct_config,
    mediums::MediumRef,
    phases::{isotropic::IsotropicConfig, PhaseFunction, PhaseFunctionConfig},
    samplers::{Sampler, SamplerInterface},
    textures::{
        constantspectrum::SpectrumDisplayMode, ConstantSpectrumConfig, Texture, TextureConfig,
        TextureInterface,
    },
};
use std::fmt::Debug;

#[cfg(feature = "forward_autodiff")]
use crate::base::FloatTrait;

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
    mu_a: TextureConfig = ConstantSpectrumConfig::new(Color3f::repeat(0.0), SpectrumType::Reflectance, SpectrumDisplayMode::Raw).into(),
    #[serde(deserialize_with = "texture_or_reflectance_spectrum")]
    mu_s: TextureConfig = ConstantSpectrumConfig::new(Color3f::repeat(1.0), SpectrumType::Reflectance, SpectrumDisplayMode::Raw).into(),
    phase_function : PhaseFunctionConfig = PhaseFunctionConfig::Isotropic(IsotropicConfig::default())
});

impl From<HomogeneousConfig> for Homogeneous {
    /// Constructs a homogeneous medium from a given configuration
    fn from(mut config: HomogeneousConfig) -> Self {
        if let TextureConfig::BitmapTexture(config) = &mut config.mu_a {
            if let DataFormat::Auto = config.format {
                config.format = DataFormat::ReflectanceRgb;
            }
        }

        if let TextureConfig::BitmapTexture(config) = &mut config.mu_s {
            if let DataFormat::Auto = config.format {
                config.format = DataFormat::ReflectanceRgb;
            }
        }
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
        let mu_a = self.mu_a.eval(medium_entry_its);
        let mu_s = self.mu_s.eval(medium_entry_its);
        let mu_t = mu_a + mu_s;

        let sampled_distance = -(1.0 - sampler.next()).ln() * (1.0 / mu_t[sampled_channel]);

        if sampled_distance < distance_to_surface {
            // We sampled a volume interaction
            // Computing the transmittance of the sampled distance
            let transmittance = (-sampled_distance * mu_t).exp();
            // Compute the probabality of the sampled distance p(t)
            let mut dist_volume_pdf = Float::from(0.0);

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
        let mu_t = self.mu_a.eval(medium_entry_its) + self.mu_s.eval(medium_entry_its);

        (-distance * mu_t).exp()
    }
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;
    use crate::{
        base::configparsing::{
            ui::{ConfigurableUi, UpdateWith},
            Configurable, TnkiConfigId,
        },
        scene::SceneEdit,
    };
    use std::collections::HashMap;

    impl UpdateWith<HomogeneousConfig> for Homogeneous {}

    impl ConfigurableUi for HomogeneousConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::Context,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.vertical(|ui| {
                egui::CollapsingHeader::new("mu_a (absorption)")
                    .id_source(format!("mu_a_{:?}", self.id()))
                    .default_open(true)
                    .show(ui, |ui| {
                        if self.mu_a.configurable_ui(ui, ctx, scene_edits) {
                            update_parent = true;
                        }
                    });

                egui::CollapsingHeader::new("mu_s (scattering)")
                    .id_source(format!("mu_s_{:?}", self.id()))
                    .default_open(true)
                    .show(ui, |ui| {
                        if self.mu_s.configurable_ui(ui, ctx, scene_edits) {
                            update_parent = true;
                        }
                    });
            });

            ui.group(|ui| {
                ui.colored_label(egui::Color32::from_rgb(100, 150, 250), "\tphase function");
                ui.add_space(-4.0);
                ui.separator();

                self.phase_function.configurable_ui(ui, ctx, scene_edits)
            });

            update_parent
        }
    }
}
