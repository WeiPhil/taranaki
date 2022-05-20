use std::{fmt::Debug, path::PathBuf};

use crate::{
    base::{
        bbox::Bbox3f,
        bitmap::{BitmapStorage, DataFormat},
        configparsing::{Configurable, TnkiConfigId},
        mipmap::Mipmap,
        ray::Ray,
        records::{DirectLightRecord, Measure, PositionRecord},
        spectrum::{SpectralPdf, Spectrum, Zero},
        transform::{Transform2Config, Transform3, Transform3Config},
        vector::*,
        warp, Float, ScalarFloat, INV_2PI, INV_PI, PI,
    },
    emitters::EmitterInterface,
    gen_struct_config,
    scene::Scene,
    textures::{BitmapTexture, BitmapTextureConfig, TextureInterface},
};
use warp::HierarchicalWarp;

#[cfg(feature = "forward_autodiff")]
use crate::base::FloatTrait;

/**
 *  An environment map emitter represents a spherical radiance distribution
 *  also called Image-Based Lighting (IBL).
 *  The IBL simulates the emitted radiance from an infinite distance for all
 *  incoming direction.
*/
#[derive(Debug, Clone)]
pub struct EnvironmentEmitter {
    /// A texture representing the environment map
    env_map: BitmapTexture,
    scene_center: Option<Point3f>,
    scene_radius: Option<Float>,
    hierarchical: HierarchicalWarp,
    env_to_world: Transform3,
    world_to_env: Transform3,
    config_id: TnkiConfigId,
}

gen_struct_config!(EnvironmentEmitterConfig for EnvironmentEmitter, {
    rescale : ScalarFloat = 1.0,
    filename: PathBuf = PathBuf::new(),
    format : DataFormat = DataFormat::IlluminantRgb,
    to_world: Transform3Config = Transform3Config::default(),
    uv_transform: Transform2Config = Transform2Config::default(),
    #[serde(skip)]
    changed_filename : bool = false,
});

impl From<EnvironmentEmitterConfig> for EnvironmentEmitter {
    /// Create a new area emitter with the given intensity and associated mesh
    fn from(config: EnvironmentEmitterConfig) -> EnvironmentEmitter {
        let config_id = config.id();
        let env_map = BitmapTexture::from(BitmapTextureConfig::new(
            config.filename,
            config.rescale,
            config.format,
            config.uv_transform,
            config.changed_filename,
        ));

        let not_power_of_two = env_map.storage().width().next_power_of_two()
            != env_map.storage().width()
            || env_map.storage().height().next_power_of_two() != env_map.storage().height();

        // Create mipmap for hierarchicalwarp
        info!("Creating mipmap for hierarchical sampling..");

        let hierarchical = if not_power_of_two {
            error!(
                "Only power of two bitmaps are supported for now, falling back to constant bitmap"
            );
            let mut bitmap = BitmapStorage::from_float3(
                vec![Vector3f::new(1.0, 1.0, 1.0)],
                Vector2s::new(1usize, 1),
                DataFormat::Raw3,
            );
            bitmap.convert_into(config.format);
            HierarchicalWarp::new(Mipmap::new(&bitmap, true))
        } else {
            // The hierarchical warp will Convert Bitmap to luminance values and adjust luminance for spherical mapping distortion
            HierarchicalWarp::new(Mipmap::new(env_map.storage(), true))
        };
        info!("Done!");

        let env_to_world: Transform3 = config.to_world.into();
        let world_to_env: Transform3 = env_to_world.inverse();

        EnvironmentEmitter {
            env_map,
            scene_center: None,
            scene_radius: None,
            hierarchical,
            env_to_world,
            world_to_env,
            config_id,
        }
    }
}

impl EnvironmentEmitter {
    /// Configures an environment emitter for the given scene bbox and center
    pub fn configure(&mut self, scene_bbox: &Bbox3f, scene_center: Point3f) {
        self.scene_center = Some(scene_center);
        self.scene_radius = Some((scene_bbox.max - scene_center).norm());
    }
}

impl EmitterInterface for EnvironmentEmitter {
    fn eval_env(&self, ray: &Ray) -> Spectrum {
        let dir = self.world_to_env * ray.dir;
        // Compute theta and phi in spherical coordinates from
        let theta = dir.y.clamp(-1.0, 1.0).acos();
        let mut phi = dir.x.atan2(-dir.z);
        if phi < 0.0 {
            phi += 2.0 * PI;
        }
        let uv = Point2f::new(phi * INV_2PI, 1.0 - theta * INV_PI);
        #[cfg(feature = "rgb")]
        {
            self.env_map.eval_at(&uv)
        }
        #[cfg(feature = "spectral")]
        {
            self.env_map.eval_at(&uv, &ray.wavelengths)
        }
    }

    fn sample_direct(
        &self,
        rec: &mut DirectLightRecord,
        sample: Vector2f,
        _scene: &Scene,
    ) -> Spectrum {
        rec.measure = Measure::SolidAngle;

        let (sampled_pos, pdf) = self.hierarchical.sample(sample);

        let eval_emit;
        #[cfg(feature = "rgb")]
        {
            eval_emit = self
                .env_map
                .eval_at(&Point2f::new(sampled_pos.x, 1.0 - sampled_pos.y))
        }
        #[cfg(feature = "spectral")]
        {
            eval_emit = self.env_map.eval_at(
                &Point2f::new(sampled_pos.x, 1.0 - sampled_pos.y),
                &rec.ref_its.wavelengths,
            );
        }

        // Compute corresponding spherical coordinates
        let phi = sampled_pos.x * 2.0 * PI;
        let theta = sampled_pos.y * PI;

        let (sin_theta, cos_theta) = theta.sin_cos();
        let (sin_phi, cos_phi) = phi.sin_cos();

        rec.dir = Some(
            self.env_to_world * Vector3f::new(sin_theta * sin_phi, cos_theta, -sin_theta * cos_phi),
        );
        rec.dist = Some(Float::from(ScalarFloat::MAX));

        // Apply the jacobian of the transformation from the envmap pdf to solid angle measure
        // g(u,v)  = (PI * sampled_pos.y, 2*PI * sampled_pos.x) = (theta,phi) -> det|J| = 2*PI^2
        // then teh  spherical to cartesian det|J| = sin_theta
        if pdf != 0.0 && sin_theta != 0.0 {
            rec.pdf = SpectralPdf::from(pdf / (2.0 * PI * PI * sin_theta));
            eval_emit / rec.pdf
        } else {
            rec.pdf = SpectralPdf::zero();
            Spectrum::zero()
        }
    }

    fn pdf_direct(&self, rec: &DirectLightRecord, _scene: &Scene) -> SpectralPdf {
        debug_assert_eq!(rec.measure, Measure::SolidAngle);
        let dir = self.world_to_env * rec.dir.unwrap();
        // Compute theta and phi in spherical coordinates from
        let theta = dir.y.clamp(-1.0, 1.0).acos();
        let mut phi = dir.x.atan2(-dir.z);
        if phi < 0.0 {
            phi += 2.0 * PI;
        }

        let pdf = self
            .hierarchical
            .pdf(Vector2f::new(phi * INV_2PI, theta * INV_PI));

        let sin_theta = theta.sin();
        if pdf != 0.0 && sin_theta != 0.0 {
            SpectralPdf::from(pdf / (2.0 * PI * PI * sin_theta))
        } else {
            SpectralPdf::zero()
        }
    }

    #[allow(unreachable_code)]
    fn eval_position(&self, _emit_pos_rec: &PositionRecord, _ray: &Ray) -> Spectrum {
        // Not used yet for distant lights
        unreachable!();

        // No position can be created on an environment emitter as it is not tied to a mesh
        // `emitted_radiance` is used instead to evaluate the radiance incoming from a certain
        // direction
        Spectrum::zero()
    }

    #[allow(unreachable_code)]
    fn sample_position(&self, _sample: Vector2f, _scene: &Scene) -> PositionRecord {
        // Not used yet for distant lights
        unreachable!();

        let dir = warp::square_to_uniform_sphere(_sample);

        PositionRecord {
            pos: self.scene_center.unwrap() + dir * self.scene_radius.unwrap(),
            n: -dir,
            pdf: warp::square_to_uniform_sphere_pdf(),
            measure: Measure::SolidAngle,
        }
    }

    #[allow(unreachable_code)]
    fn pdf_position(&self, _pos_sample: &mut PositionRecord, _scene: &Scene) -> SpectralPdf {
        // Not used yet for distant lights
        unreachable!();

        _pos_sample.pdf = warp::square_to_uniform_sphere_pdf();
        _pos_sample.measure = Measure::SolidAngle;
        SpectralPdf::from(_pos_sample.pdf)
    }

    fn is_environment(&self) -> bool {
        true
    }

    fn config_id(&self) -> TnkiConfigId {
        self.config_id
    }
}

#[cfg(feature = "gui")]
mod gui {

    use std::collections::HashMap;

    use super::*;
    use crate::{
        base::{
            configparsing::ui::{
                browse_bitmap_file, configure_filename, update_on_drag_or_lost_focus,
                ConfigurableUi, UpdateWith,
            },
            filemanager::FileManager,
        },
        scene::SceneEdit,
    };

    impl UpdateWith<EnvironmentEmitterConfig> for EnvironmentEmitter {
        /// Updates a loaded environment map with a new config (and avoiding any bitmap reloading)
        fn update_with(&mut self, config: EnvironmentEmitterConfig) {
            if config.id() != self.config_id() {
                debug!("Updating from a configurable with distinct id!");
            }
            if !config.changed_filename {
                self.env_to_world = config.to_world.into();
                self.world_to_env = self.env_to_world.inverse();
                self.env_map.set_rescale(config.rescale);
            } else {
                *self = config.into();
            }
        }
    }

    impl ConfigurableUi for EnvironmentEmitterConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::Context,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut should_update = false;
            egui::CollapsingHeader::new("Environment Emitter")
                .id_source(self.id())
                .default_open(true)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label("filename");

                            if let Some(new_filename) =
                                configure_filename(ui, &mut self.filename, &browse_bitmap_file)
                            {
                                self.filename = new_filename;
                                self.changed_filename = true;
                                should_update = true;
                            } else {
                                self.changed_filename = false;
                            }
                            if !FileManager::exists(&self.filename) {
                                ui.indent(format!("filename_env_{:?}", self.id), |ui| {
                                    ui.colored_label(
                                        egui::Color32::from_rgb(200, 100, 100),
                                        "File does not exist",
                                    );
                                });
                            }
                        })
                    });
                    ui.horizontal(|ui| {
                        ui.label("rescale");
                        update_on_drag_or_lost_focus(
                            ui.add(
                                egui::DragValue::new(&mut self.rescale)
                                    .speed(0.01)
                                    .clamp_range(0.0..=ScalarFloat::MAX)
                                    .prefix("x: "),
                            ),
                            &mut should_update,
                        );
                    });
                    ui.add_space(4.0);
                    ui.group(|ui| {
                        ui.colored_label(egui::Color32::from_rgb(100, 150, 250), "\tto_world");
                        ui.add_space(-4.0);
                        ui.separator();
                        ui.vertical(|ui| {
                            if self.to_world.configurable_ui(ui, ctx, scene_edits) {
                                should_update = true;
                            }
                        });
                    });
                    ui.add_space(4.0);
                    ui.group(|ui| {
                        ui.colored_label(egui::Color32::from_rgb(100, 150, 250), "\tuv_transform");
                        ui.add_space(-4.0);
                        ui.separator();
                        ui.vertical(|ui| {
                            if self.uv_transform.configurable_ui(ui, ctx, scene_edits) {
                                should_update = true;
                            }
                        });
                    });
                });

            if should_update {
                let prev_config_id = self.id();
                let new_config = self.clone();
                scene_edits.insert(
                    new_config.id(),
                    Box::new(move |scene: &mut Scene| {
                        scene.update_environment(prev_config_id, new_config)
                    }),
                );
            }
            false
        }
    }
}
