use super::SensorInterface;
use crate::{
    base::{
        ray::Ray,
        spectrum::Spectrum,
        transform::{LookatConfig, Transform3, Transform3Config, Transform3VariantConfig},
        vector::*,
        Float,
    },
    film::{Film, FilmConfig},
    gen_struct_config,
    samplers::Sampler,
};
use std::fmt::Debug;

#[cfg(feature = "spectral")]
use crate::{base::spectrum::SampledWavelengths, samplers::SamplerInterface};

#[derive(Clone)]
pub struct Perspective {
    /// The film on which the image will be displayed
    film: Film,
    /// Transformation to be applied to any ray sent by the camera
    camera_to_world: Transform3,
    /// Transformation from normalized image plane coordinates to camera space.
    sample_to_camera: Transform3,
    /// Transformation from camera space to normalized image plane coordinates.
    camera_to_sample: Transform3,
}

gen_struct_config!(PerspectiveConfig for Perspective, {
    fov : Float = 30.0,
    film : FilmConfig = FilmConfig::default(),
    to_world: Transform3Config = Transform3Config(vec![Transform3VariantConfig::Lookat(LookatConfig::default())]),
});

impl Perspective {
    pub fn new(config: PerspectiveConfig) -> Perspective {
        let film: Film = config.film.into();

        let z_near = 0.0001;
        let z_far = 10000.0;

        // A perspective projection transform to transform the perspective frustum into a cube
        let perspective =
            Transform3::perspective(film.aspect_ratio, config.fov.to_radians(), z_near, z_far);

        // After projecting into clip space we rescale the image space between 0 and 1 and make sure
        // the top left corner of the image space corresponds to (0,0) and the bottom right to (1,1)
        let to_ndc = Transform3::scale(Vector3f::new(-0.5, -0.5, 1.0))
            * Transform3::translation(Vector3f::new(-1.0, -1.0, 0.0));

        /* Applies a perspective projection followed by a translation and
        scaling factor to land in normalized device coordinates (NDC) between 0 and 1. */
        let camera_to_sample = to_ndc * perspective;
        let sample_to_camera = camera_to_sample.inverse();

        Perspective {
            film,
            camera_to_world: config.to_world.into(),
            sample_to_camera,
            camera_to_sample,
        }
    }

    pub fn update_except_film_from(&mut self, config: PerspectiveConfig) {
        let z_near = 0.0001;
        let z_far = 10000.0;

        // A perspective projection transform to transform the perspective frustum into a cube
        let perspective = Transform3::perspective(
            self.film.aspect_ratio,
            config.fov.to_radians(),
            z_near,
            z_far,
        );

        // After projecting into clip space we rescale the image space between 0 and 1 and make sure
        // the top left corner of the image space corresponds to (0,0) and the bottom right to (1,1)
        let to_ndc = Transform3::scale(Vector3f::new(-0.5, -0.5, 1.0))
            * Transform3::translation(Vector3f::new(-1.0, -1.0, 0.0));

        /* Applies a perspective projection followed by a translation and
        scaling factor to land in normalized device coordinates (NDC) between 0 and 1. */
        self.camera_to_sample = to_ndc * perspective;
        self.sample_to_camera = self.camera_to_sample.inverse();
        self.camera_to_world = config.to_world.into();
    }
}

impl SensorInterface for Perspective {
    /// Samples a ray for a sample position on the normalized image plane
    #[allow(unused_variables)]
    fn sample_ray(&self, pixel_pos: Point2f, sampler: &mut Sampler) -> (Ray, Spectrum) {
        let sample_pos = pixel_pos.coords.component_mul(&self.film.inv_resolution);
        let near_p = self.sample_to_camera * Point3f::new(sample_pos.x, sample_pos.y, 0.0);

        // Create a new ray at passing through the near_p point on the plane
        // and transform it to world coordinate
        #[cfg(not(feature = "spectral"))]
        {
            (
                Ray::new(
                    self.camera_to_world * Point3f::new(0.0, 0.0, 0.0),
                    self.camera_to_world * near_p.coords.normalize(),
                    0.0,
                ),
                Spectrum::from(1.0),
            )
        }
        #[cfg(feature = "spectral")]
        {
            // Additionally sample a wavelength if using the spectral mode
            let (sampled_wavelengths, wavelength_pdf, weight) =
                SampledWavelengths::sample_spectrum(sampler.next());
            (
                Ray::new(
                    self.camera_to_world * Point3f::new(0.0, 0.0, 0.0),
                    self.camera_to_world * near_p.coords.normalize(),
                    0.0,
                    sampled_wavelengths,
                    wavelength_pdf,
                ),
                weight,
            )
        }
    }

    fn film(&self) -> &Film {
        &self.film
    }

    fn film_mut(&mut self) -> &mut Film {
        &mut self.film
    }
}

impl Debug for Perspective {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "Perspective [ camera_to_world = {},
             sample_to_camera = {},
             camera_to_sample = {} ]",
            self.camera_to_world, self.sample_to_camera, self.camera_to_sample,
        )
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
        sensors::SensorConfig,
    };
    use std::collections::HashMap;

    impl ConfigurableUi for PerspectiveConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_sensor_except_film = false;

            ui.vertical_centered_justified(|ui| {
                ui.horizontal(|ui| {
                    ui.label("field of view");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.fov)
                                .clamp_range(0.0001..=Float::MAX)
                                .speed(0.05),
                        ),
                        &mut update_sensor_except_film,
                    );
                });
            });

            ui.group(|ui| {
                ui.colored_label(egui::Color32::from_rgb(100, 150, 250), "\tfilm");
                ui.add_space(-4.0);
                ui.separator();
                if self.film.configurable_ui(ui, ctx, scene_edits) {
                    let config = self.clone();
                    if let Some(_) = scene_edits.insert(
                        self.id,
                        Box::new(|scene, _id| {
                            scene.replace_sensor(SensorConfig::Perspective(config))
                        }),
                    ) {
                        warn!(
                            "[perspective] A scene edit still has to be processed, ignoring change"
                        );
                    }
                }
            });
            ui.add_space(4.0);
            ui.group(|ui| {
                ui.colored_label(egui::Color32::from_rgb(100, 150, 250), "\tto_world");
                ui.add_space(-4.0);
                ui.separator();
                ui.vertical(|ui| {
                    if self.to_world.configurable_ui(ui, ctx, scene_edits) {
                        update_sensor_except_film = true;
                    }
                });
            });

            if update_sensor_except_film {
                let sensor_config_clone = SensorConfig::Perspective(self.clone());
                if let Some(_) = scene_edits.insert(
                    self.id,
                    Box::new(|scene, _id| scene.update_sensor_except_film(sensor_config_clone)),
                ) {
                    warn!("[perspective] A scene edit still has to be processed, ignoring change");
                }
            }
            false
        }
    }
}
