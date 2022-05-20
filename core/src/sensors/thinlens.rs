use super::SensorInterface;
use crate::{
    base::{
        ray::Ray,
        spectrum::Spectrum,
        transform::{LookatConfig, Transform3, Transform3Config, Transform3VariantConfig},
        vector::*,
        warp, Float,
    },
    film::{Film, FilmConfig},
    gen_struct_config,
    samplers::{Sampler, SamplerInterface},
};
use std::fmt::Debug;

#[cfg(feature = "spectral")]
use crate::base::spectrum::SampledWavelengths;

#[cfg(feature = "forward_autodiff")]
use crate::base::FloatTrait;

#[derive(Clone)]
pub struct Thinlens {
    /// The film on which the image will be displayed
    film: Film,
    /// The lens radius, i.e. half of its aperture
    lens_radius: Float,
    /// The distance (z) at which the focus plane is located
    focus_dist: Float,
    /// Transformation to be applied to any ray sent by the camera
    camera_to_world: Transform3,
    /// Transformation from normalized image plane coordinates to camera space.
    sample_to_camera: Transform3,
    /// Transformation from camera space to normalized image plane coordinates.
    camera_to_sample: Transform3,
    /// Shutter open time for motion blur
    shutter_start: Float,
    /// Shutter close time for motion blur
    shutter_end: Float,
}

gen_struct_config!(ThinlensConfig for Thinlens, {
    fov : Float = Float::from(30.0),
    aperture: Float = Float::from(0.01),
    focus_dist: Float = Float::from(1.0),
    shutter_start: Float = Float::from(0.0),
    shutter_end: Float = Float::from(1.0),
    film: FilmConfig = FilmConfig::default(),
    to_world: Transform3Config = Transform3Config(vec![Transform3VariantConfig::Lookat(LookatConfig::default())]),
});

impl From<ThinlensConfig> for Thinlens {
    fn from(config: ThinlensConfig) -> Thinlens {
        // TODO: check that aperture is positive non zero when creating a thinlens
        let film: Film = config.film.into();

        let z_near = Float::from(0.0001);
        let z_far = Float::from(10000.0);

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

        Thinlens {
            film,
            lens_radius: config.aperture * 0.5,
            focus_dist: config.focus_dist,
            camera_to_world: config.to_world.into(),
            sample_to_camera,
            camera_to_sample,
            shutter_start: config.shutter_start,
            shutter_end: config.shutter_end,
        }
    }
}

impl SensorInterface for Thinlens {
    fn sample_ray(&self, pixel_pos: Point2f, sampler: &mut Sampler) -> (Ray, Spectrum) {
        let sample_pos = pixel_pos.coords.component_mul(&self.film.inv_resolution);
        // Point on the near plane (at z=0)
        let near_p: Point3f =
            self.sample_to_camera * Point3f::new(sample_pos.x, sample_pos.y, Float::from(0.0));

        /*
         *  Two ingredients allow us to easilly model a thin-lens camera:
         *      1. Any ray passing through the center of the lens is unaltered. We can thus use the ray
         *         that a pinhole camera would have sampled and use it to find the intersection on the
         *         focus plane.
         *      2. Any ray passing through that point that hits an object will correctly focus the object
         *         on the film irrespective of which point on the lens has been sampled. We can thus construct
         *         such a ray by setting the direction of the ray as (point_on_focus_plane - point_on_the_lens)
         */
        let point_lens: Vector2f =
            self.lens_radius * warp::square_to_uniform_disk(sampler.next_2d());
        let point_lens = Point3f::new(point_lens.x, point_lens.y, Float::from(0.0));

        // Get the intersection point on the focus plane using fact 1.
        // (i.e. ray_at( t = self.focus_dist / near_p.z) = o + dir * t = Point(0,0,0) + near_p * t)
        let point_focus: Point3f = near_p * (self.focus_dist / near_p.z);

        // Get the direction of the ray using fact 2.
        let dir = (point_focus - point_lens).normalize();

        // Construct the ray after converting the origin and direction from camera to world space
        // Additionally sample a point in time in the given shutter open/close time
        #[cfg(not(feature = "spectral"))]
        {
            (
                Ray::new(
                    self.camera_to_world * point_lens,
                    self.camera_to_world * dir,
                    warp::lerp_1d(sampler.next(), self.shutter_start, self.shutter_end),
                ),
                Spectrum::from(1.0),
            )
        }
        #[cfg(feature = "spectral")]
        {
            // Additionally sample a wavelength if using the spectral mode
            let (sampled_wavelength, wavelength_pdf, weight) =
                SampledWavelengths::sample_spectrum(sampler.next());
            (
                Ray::new(
                    self.camera_to_world * point_lens,
                    self.camera_to_world * dir,
                    warp::lerp_1d(sampler.next(), self.shutter_start, self.shutter_end),
                    sampled_wavelength,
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

impl Debug for Thinlens {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "Perspective [ aperture = {},
             focus_dist = {},
             camera_to_world = {},
             sample_to_camera = {},
             camera_to_sample = {} ]",
            self.lens_radius * 2.0,
            self.focus_dist,
            self.camera_to_world,
            self.sample_to_camera,
            self.camera_to_sample,
        )
    }
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;
    use crate::{
        base::configparsing::{
            ui::{update_on_drag_or_lost_focus, ConfigurableUi, UpdateWith},
            Configurable, TnkiConfigId,
        },
        base::{Float, ScalarFloat},
        scene::SceneEdit,
    };
    #[cfg(feature = "forward_autodiff")]
    use egui::emath::Numeric;
    use std::collections::HashMap;

    impl UpdateWith<ThinlensConfig> for Thinlens {
        fn update_with(&mut self, config: ThinlensConfig) {
            let z_near = Float::from(0.0001);
            let z_far = Float::from(10000.0);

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

            self.lens_radius = config.aperture * 0.5;
            self.focus_dist = config.focus_dist;
            self.camera_to_world = config.to_world.into();
            self.shutter_start = config.shutter_start;
            self.shutter_end = config.shutter_end;
        }
    }

    impl ConfigurableUi for ThinlensConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::Context,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_sensor_except_film = false;

            ui.vertical_centered_justified(|ui| {
                ui.horizontal(|ui| {
                    ui.label("field of view");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.fov)
                                .clamp_range(0.0001..=ScalarFloat::MAX)
                                .speed(0.05),
                        ),
                        &mut update_sensor_except_film,
                    );
                });

                ui.horizontal(|ui| {
                    ui.label("aperture");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.aperture)
                                .clamp_range(0.0001..=ScalarFloat::MAX)
                                .speed(0.005),
                        ),
                        &mut update_sensor_except_film,
                    );
                });

                ui.horizontal(|ui| {
                    ui.label("focus distance");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.focus_dist)
                                .clamp_range(Float::from(0.0001)..=Float::MAX)
                                .speed(0.005),
                        ),
                        &mut update_sensor_except_film,
                    );
                });

                ui.horizontal(|ui| {
                    ui.label("shutter");
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.shutter_start)
                                .clamp_range(Float::from(0.0001)..=Float::MAX)
                                .speed(0.005)
                                .prefix("start:"),
                        ),
                        &mut update_sensor_except_film,
                    );
                    update_on_drag_or_lost_focus(
                        ui.add(
                            egui::DragValue::new(&mut self.shutter_end)
                                .clamp_range(self.shutter_start..=Float::MAX)
                                .speed(0.005)
                                .prefix("end:"),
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
                    let new_config = self.clone();
                    scene_edits.insert(
                        new_config.id(),
                        Box::new(|scene| scene.replace_sensor(new_config.into())),
                    );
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
                let sensor_config = self.clone();
                scene_edits.insert(
                    sensor_config.id(),
                    Box::new(|scene| scene.update_sensor(sensor_config.into())),
                );
            }
            false
        }
    }
}
