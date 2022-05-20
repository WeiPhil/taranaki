pub mod bvh;
pub mod kdtree;
pub mod plain;

use crate::{
    base::{
        bbox::Bbox3f,
        configparsing::{Configurable, TnkiConfigId},
        ray::{Ray, ShadowRay},
        records::ItsRecord,
    },
    gen_enum_config,
    scene::Scene,
    shapes::*,
};
use slotmap::{new_key_type, HopSlotMap};

pub use self::{bvh::*, kdtree::*, plain::*};

new_key_type! {
    pub struct ShapeKey;
}

pub type ShapeMap = HopSlotMap<ShapeKey, Shape>;

/// A generic shape acceleration enum to store concrete types that implement the ShapeAccelInterface trait
#[enum_dispatch(ShapeAccelInterface)]
#[derive(Debug, Clone)]
pub enum ShapeAccel {
    KdTree,
    Bvh,
    Plain,
}

gen_enum_config!(ShapeAccelConfig for ShapeAccel, {
    KdTree as "kdtree" : KdTreeConfig,
    Bvh as "bvh" : BvhConfig,
    Plain as "plain" : PlainConfig,
});

impl Default for ShapeAccelConfig {
    fn default() -> Self {
        ShapeAccelConfig::KdTree(KdTreeConfig::default())
    }
}

#[enum_dispatch]
pub trait ShapeAccelInterface {
    /// Sets the shape references used by the acceleration
    fn set_shapes(&mut self, shapes: Vec<ShapeKey>);

    /// Remove a shape used by the acceleration (invalidates the acceleration)
    fn remove_shape(&mut self, shape: ShapeKey);

    /// Removes all the shapes referenced by the acceleration data-structure and returns them
    fn remove_shapes(&mut self) -> Vec<ShapeKey>;

    /// Adds a shape reference to the acceleration (invalidates the acceleration)
    fn add_shape(&mut self, shape: ShapeKey);

    /// Returns the shape references used by the acceleration
    fn shapes(&self) -> &Vec<ShapeKey>;

    /// Returns the bbox of the acceleration data-structure, i.e. the bbox that includes all the shapes contained
    fn bbox(&self) -> &Bbox3f;

    /// Builds the acceleration data-structure
    fn build(&mut self, shapes: &ShapeMap);

    /* Intersection Methods */

    /// Intersect a ray with the shape group and returns a possible intersection with a primitive
    fn ray_intersect<'a, 'b>(&'a self, ray: &'b Ray, scene: &'a Scene) -> Option<ItsRecord<'a>>;

    /// Intersect a shadow ray with the shape group and returns wether any primitive was intersected
    fn shadow_ray_intersect(&self, ray: &ShadowRay, scene: &Scene) -> bool;

    /// Wether the acceleration data-structure can be used or wether it needs to be rebuilt.
    fn valid(&self) -> bool;

    /// Forces an invalidation of the acceleration. In which case it needs to be rebuilt.
    fn invalidate(&mut self);

    /// Returns the unique id of the configuration used to create this shape group
    fn config_id(&self) -> TnkiConfigId;
}

#[cfg(feature = "gui")]
mod gui {

    use std::collections::HashMap;

    use super::*;
    use crate::{
        base::{configparsing::ui::ConfigurableUi, filemanager::FileManager},
        scene::{Scene, SceneEdit},
        selectable_enum_config_types,
        shapes::SphereConfig,
    };

    impl ShapeAccelConfig {
        fn shape_creation_window(
            shapes: &mut Vec<ShapeConfig>,
            shape_creation: &mut Option<ShapeConfig>,
            accel_config_id: TnkiConfigId,
            ctx: &egui::Context,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) {
            let mut open_window = shape_creation.is_some();
            egui::Window::new("Shape Creation")
                .id(egui::Id::new(format!(
                    "shape_creation_{:?}",
                    accel_config_id
                )))
                .resizable(true)
                .vscroll(true)
                .hscroll(true)
                .open(&mut open_window)
                .show(ctx, |ui| {
                    if let Some(shape_config) = shape_creation {
                        let shape_type = shape_config.enum_type();
                        let mut shape_replace = None;
                        ui.vertical_centered_justified(|ui| {
                            ui.horizontal(|ui| {
                                ui.label("Shape type: ");
                                egui::ComboBox::from_id_source("change_shape_combobox")
                                    .selected_text(shape_type.to_string())
                                    .show_ui(ui, |ui| {
                                        selectable_enum_config_types!(
                                            ui,
                                            shape_replace,
                                            ShapeType,
                                            [TriangleMesh, Rectangle, Cube, Sphere, Aggregate]
                                        );
                                    });
                            })
                        });
                        if let Some(shape_type) = shape_replace {
                            *shape_config = shape_type.into_default_config();
                        }
                        let mut dummy_scene_edits = HashMap::new();
                        shape_config.configurable_ui(ui, ctx, &mut dummy_scene_edits);
                    }
                    ui.separator();

                    ui.vertical_centered_justified(|ui| {
                        // Only triangle meshes are effectively an issue if not configured correctly
                        let valid_config =
                            if let Some(ShapeConfig::TriangleMesh(config)) = &shape_creation {
                                FileManager::exists(&config.filename)
                            } else {
                                true
                            };
                        if ui
                            .add_enabled(
                                valid_config,
                                egui::Button::new(
                                    egui::RichText::new("✔ Ok")
                                        .color(egui::Color32::from_rgb(65, 150, 60)),
                                ),
                            )
                            .clicked()
                            && valid_config
                        {
                            if let Some(new_shape_config) = shape_creation.take() {
                                let new_shape_config_clone = new_shape_config.clone();
                                shapes.push(new_shape_config);
                                scene_edits.insert(
                                    new_shape_config_clone.id(),
                                    Box::new(move |scene: &mut Scene| {
                                        scene.add_shape(new_shape_config_clone, accel_config_id);
                                    }),
                                );
                            }
                        }
                        if ui
                            .add(egui::Button::new(
                                egui::RichText::new("✖ Cancel")
                                    .color(egui::Color32::from_rgb(200, 100, 100)),
                            ))
                            .clicked()
                        {
                            *shape_creation = None;
                        }
                    });
                });

            if !open_window {
                *shape_creation = None;
            }
        }
    }

    impl ConfigurableUi for ShapeAccelConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::Context,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let accel_config_id = self.id();
            let accel_name = self.enum_type().to_string();

            ui.vertical_centered_justified(|ui| {
                let (shape_configs, shape_creation) = match self {
                    ShapeAccelConfig::KdTree(config) => {
                        (&mut config.shapes, &mut config.shape_creation)
                    }
                    ShapeAccelConfig::Bvh(config) => {
                        (&mut config.shapes, &mut config.shape_creation)
                    }
                    ShapeAccelConfig::Plain(config) => {
                        (&mut config.shapes, &mut config.shape_creation)
                    }
                };

                let mut shape_to_delete = None;

                egui::CollapsingHeader::new(accel_name)
                    .id_source(accel_config_id)
                    .default_open(true)
                    .show(ui, |ui| {
                        egui::ScrollArea::horizontal().show(ui, |ui| {
                            for (shape_idx, shape_config) in shape_configs.iter_mut().enumerate() {
                                ui.horizontal(|ui| {
                                    if ui
                                        .add(egui::Button::new(
                                            egui::RichText::new("🗑")
                                                .color(egui::Color32::from_rgb(200, 100, 100)),
                                        ))
                                        .clicked()
                                    {
                                        let shape_id = shape_config.id();
                                        shape_to_delete = Some(shape_idx);
                                        scene_edits.insert(
                                            shape_id,
                                            Box::new(move |scene| scene.remove_shape(shape_id)),
                                        );
                                    }
                                    shape_config.configurable_ui(ui, ctx, scene_edits);
                                });
                                ui.separator();
                            }

                            ui.vertical_centered_justified(|ui| {
                                if ui.button("➕ ⬟").on_hover_text("Add a new Shape").clicked()
                                    && shape_creation.is_none()
                                {
                                    *shape_creation =
                                        Some(ShapeConfig::Sphere(SphereConfig::default()));
                                }
                            });
                        });
                    });

                if let Some(shape_idx) = shape_to_delete {
                    shape_configs.remove(shape_idx);
                }

                ShapeAccelConfig::shape_creation_window(
                    shape_configs,
                    shape_creation,
                    accel_config_id,
                    ctx,
                    scene_edits,
                );

                ui.separator();

                let mut accel_replace = None;

                egui::ComboBox::from_id_source(format!("combobox : {:?}", accel_config_id))
                    .selected_text("Replace Acceleration")
                    .show_ui(ui, |ui| {
                        selectable_enum_config_types!(
                            ui,
                            accel_replace,
                            ShapeAccelType,
                            [KdTree, Bvh, Plain]
                        );
                    });

                if let Some(accel_type) = accel_replace {
                    let new_accel: ShapeAccelConfig = match accel_type {
                        ShapeAccelType::KdTree => {
                            KdTreeConfig::new(shape_configs.clone(), shape_creation.clone()).into()
                        }
                        ShapeAccelType::Bvh => {
                            BvhConfig::new(shape_configs.clone(), shape_creation.clone()).into()
                        }
                        ShapeAccelType::Plain => {
                            PlainConfig::new(shape_configs.clone(), shape_creation.clone()).into()
                        }
                    };
                    let new_accel_clone = new_accel.clone();
                    *self = new_accel;
                    scene_edits.insert(
                        new_accel_clone.id(),
                        Box::new(move |scene| {
                            scene.replace_accel(accel_config_id, new_accel_clone)
                        }),
                    );
                }
            });

            false
        }
    }
}
