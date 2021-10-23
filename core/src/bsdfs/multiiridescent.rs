use super::BsdfInterface;

use crate::{
    base::records::{BsdfLobe, BsdfRecord},
    base::{
        configparsing::{Configurable, TnkiConfigId},
        frame::Frame,
        optics::{multilayered_thin_film_reflectance, reflect, refract},
        records::Measure,
        spectrum::{SpectralPdf, Spectrum},
        Float,
    },
    gen_struct_config,
    samplers::{Sampler, SamplerInterface},
};

#[cfg(feature = "rgb")]
use crate::base::spectrum::SampledWavelengths;

#[derive(Debug, Clone)]
pub struct ThinLayer {
    /// Index of refraction
    pub eta: Float,
    /// Thickness of the thin film layer (in nanometers)
    pub thickness: Float,
}

gen_struct_config!(ThinLayerConfig for ThinLayer, {
    eta: Float where "default_eta" = 1.0,
    thickness: Float where "default_thickness" = 0.0,
});

impl ThinLayer {
    pub fn new(config: ThinLayerConfig) -> Self {
        ThinLayer {
            eta: config.eta,
            thickness: config.thickness,
        }
    }
}

use std::fmt::Debug;
#[derive(Debug, Clone)]
pub struct MultiIridescent {
    /// Layers
    layers: Vec<ThinLayer>,
    /// A unique id in sync with the associated configuration
    config_id: TnkiConfigId,
}

gen_struct_config!(MultiIridescentConfig for MultiIridescent, {
    layers: Vec<ThinLayerConfig> where "default_layers" = vec![ThinLayerConfig::default();3],
});

impl MultiIridescent {
    pub fn new(config: MultiIridescentConfig) -> MultiIridescent {
        let config_id = config.id();

        MultiIridescent {
            layers: config
                .layers
                .into_iter()
                .map(|layer_config| layer_config.into())
                .collect(),
            config_id,
        }
    }
}

impl BsdfInterface for MultiIridescent {
    fn sample(&self, _bsdf_rec: &mut BsdfRecord, _sampler: &mut Sampler) -> Spectrum {
        todo!()
    }

    fn eval(&self, _bsdf_rec: &BsdfRecord) -> Spectrum {
        todo!()
    }

    fn pdf(&self, _bsdf_rec: &BsdfRecord) -> SpectralPdf {
        todo!()
    }

    fn sample_and_pdf(
        &self,
        bsdf_rec: &mut BsdfRecord,
        sampler: &mut Sampler,
    ) -> (Spectrum, SpectralPdf) {
        let cos_theta_i = Frame::cos_theta(&bsdf_rec.its.wi);

        let sampled_wavelengths = {
            // For RGB we take the wavelength corresponding to the mode of each CIE XYZ sensitivity curve
            #[cfg(feature = "rgb")]
            {
                &SampledWavelengths::from_slice(&[580.0, 550.0, 450.0])
            }
            // Otherwise we use the incoming wavelength at the intersection
            #[cfg(feature = "spectral")]
            {
                &bsdf_rec.its.wavelengths
            }
        };

        let (reflectance, cos_theta_t) =
            multilayered_thin_film_reflectance(&self.layers, cos_theta_i, sampled_wavelengths);

        if sampler.next() <= reflectance.mean() {
            // sampling a reflection
            bsdf_rec.wo = Some(reflect(&bsdf_rec.wi));
            bsdf_rec.sampled_lobe = BsdfLobe::DIRAC_REFLECTION;
            bsdf_rec.eta = 1.0;
            bsdf_rec.measure = Measure::Dirac;
            (
                Spectrum::from(reflectance / reflectance.mean()),
                SpectralPdf::from(reflectance.mean()),
            )
        } else {
            let num_layers = self.layers.len();
            // sampling a refraction
            bsdf_rec.wo = Some(refract(
                &bsdf_rec.wi,
                cos_theta_t,
                self.layers[num_layers - 1].eta / self.layers[0].eta,
                self.layers[0].eta / self.layers[num_layers - 1].eta,
            ));
            bsdf_rec.sampled_lobe = BsdfLobe::DIRAC_TRANSMISSION;
            bsdf_rec.measure = Measure::Dirac;

            /*
             *  When a transmission occurs we need to rescale the radiance to take into
             *  account the solid angle compression. This usually cancels out along a path
             *  but can lead to small errors in certain setups.
             */
            let compression;
            if cos_theta_t < 0.0 {
                bsdf_rec.eta = self.layers[num_layers - 1].eta / self.layers[0].eta;
                compression = self.layers[0].eta / self.layers[num_layers - 1].eta;
            } else {
                bsdf_rec.eta = self.layers[0].eta / self.layers[num_layers - 1].eta;
                compression = self.layers[num_layers - 1].eta / self.layers[0].eta;
            };

            (
                compression * compression * (Spectrum::from(1.0) - reflectance)
                    / (1.0 - reflectance.mean()),
                SpectralPdf::from(1.0 - reflectance.mean()),
            )
        }
    }

    fn lobes(&self) -> BsdfLobe {
        BsdfLobe::DIRAC_REFLECTION | BsdfLobe::FRONT_SIDE
    }

    fn config_id(&self) -> TnkiConfigId {
        self.config_id
    }
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;
    use crate::{
        base::configparsing::ui::{update_on_drag_or_lost_focus, ConfigurableUi},
        scene::SceneEdit,
    };
    use std::collections::HashMap;

    impl ConfigurableUi for ThinLayerConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            _ctx: &egui::CtxRef,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;
            ui.horizontal(|ui| {
                ui.label("eta");
                update_on_drag_or_lost_focus(
                    ui.add(egui::DragValue::new(&mut self.eta).speed(0.1)),
                    &mut update_parent,
                );
                ui.label("thickness");
                update_on_drag_or_lost_focus(
                    ui.add(egui::DragValue::new(&mut self.thickness).speed(1)),
                    &mut update_parent,
                );
            });

            update_parent
        }
    }

    impl ConfigurableUi for MultiIridescentConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;

            ui.colored_label(egui::Color32::from_rgb(100, 150, 250), "\tlayers");
            ui.add_space(-4.0);
            ui.separator();
            let mut remove_layer_idx = usize::MAX;
            for (idx, layer_config) in self.layers.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    if ui
                        .add(
                            egui::Button::new("🗑")
                                .text_color(egui::Color32::from_rgb(200, 100, 100)),
                        )
                        .on_hover_text("Remove the thin layer")
                        .clicked()
                    {
                        update_parent = true;
                        remove_layer_idx = idx;
                    }
                    if layer_config.configurable_ui(ui, ctx, scene_edits) {
                        update_parent = true;
                    }
                });

                ui.separator();
            }

            if remove_layer_idx != usize::MAX {
                self.layers.remove(remove_layer_idx);
            }

            if ui
                .button("➕ Layer")
                .on_hover_text("Add a thin layer")
                .clicked()
            {
                self.layers.push(ThinLayerConfig::default());
                update_parent = true;
            }

            update_parent
        }
    }
}
