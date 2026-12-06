use crate::{
    accel::{ShapeAccelInterface, *},
    base::{
        bbox::Bbox3f,
        configparsing::{Configurable, TnkiConfigId},
        ray::{Ray, ShadowRay},
        records::ItsRecord,
        ScalarFloat,
    },
    gen_struct_config,
    lighthierarchy::EmitterKey,
    scene::Scene,
    shapes::{PrimIdx, ShapeInterface},
};
use std::fmt::Debug;

use super::instance::InstanceConfig;

#[derive(Clone, Debug)]
pub struct Aggregate {
    /// The acceleration data-structure used by the aggregated shapes
    accel: ShapeAccel,
    /// The configuration id associated with this shape
    config_id: TnkiConfigId,
}

gen_struct_config!(AggregateConfig for Aggregate, {
    name : String = String::new(),
    accel : Box<ShapeAccelConfig> = Box::new(ShapeAccelConfig::KdTree(KdTreeConfig::default())),
    instances : Vec<InstanceConfig> = Vec::new(),
});

impl From<AggregateConfig> for Aggregate {
    fn from(config: AggregateConfig) -> Self {
        let config_id = config.id();
        let accel = (*config.accel).into();

        // The acceleration data-structure is build when the scene is initialised
        Aggregate { accel, config_id }
    }
}

impl Aggregate {
    pub fn accel(&self) -> &ShapeAccel {
        &self.accel
    }

    pub fn accel_mut(&mut self) -> &mut ShapeAccel {
        &mut self.accel
    }

    pub fn replace_accel(&mut self, new_accel: ShapeAccel) {
        let shapes = self.accel.remove_shapes();
        self.accel = new_accel;
        self.accel.set_shapes(shapes);
    }
}

impl ShapeInterface for Aggregate {
    fn stored_prim_num(&self) -> usize {
        1
    }

    fn effective_prim_num(&self, scene: &Scene) -> usize {
        self.accel
            .shapes()
            .iter()
            .map(|&s| scene.shape(s).effective_prim_num(scene))
            .sum()
    }

    fn ray_intersect<'a, 'b>(
        &'a self,
        idx: PrimIdx,
        ray: &'b Ray,
        scene: &'a Scene,
    ) -> Option<ItsRecord<'a>> {
        assert_eq!(idx, 0);
        self.accel.ray_intersect(ray, scene)
    }

    fn shadow_ray_intersect(&self, idx: PrimIdx, ray: &ShadowRay, scene: &Scene) -> bool {
        assert_eq!(idx, 0);
        self.accel.shadow_ray_intersect(ray, scene)
    }

    fn bbox(&self, _idx: PrimIdx, _time_start: ScalarFloat, _time_end: ScalarFloat) -> Bbox3f {
        self.accel.bbox().clone()
    }

    fn is_emitter(&self) -> bool {
        false
    }

    fn emitter_key(&self) -> Option<EmitterKey> {
        None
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
        base::configparsing::ui::{ConfigurableUi, UpdateWith},
        scene::SceneEdit,
    };

    impl UpdateWith<AggregateConfig> for Aggregate {
        fn update_with(&mut self, config: AggregateConfig) {
            if config.id() != self.config_id() {
                debug!("Updating from a configurable with distinct id!");
            }
        }
    }

    impl ConfigurableUi for AggregateConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::Context,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            egui::CollapsingHeader::new(format!(
                "Aggregate {}",
                if self.name != String::from("") {
                    String::from("(") + &self.name + ")"
                } else {
                    String::from("")
                }
            ))
            .id_source(self.id)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Name");
                    ui.text_edit_singleline(&mut self.name);
                });
                ui.group(|ui| {
                    ui.colored_label(egui::Color32::from_rgb(100, 150, 250), "\tshapes");
                    ui.add_space(-4.0);
                    ui.separator();

                    self.accel.configurable_ui(ui, ctx, scene_edits);
                });

                let mut instance_to_delete = None;

                ui.group(|ui| {
                    ui.colored_label(egui::Color32::from_rgb(100, 150, 250), "\tinstances");
                    ui.add_space(-4.0);
                    ui.separator();

                    for (instance_idx, instance_config) in self.instances.iter_mut().enumerate() {
                        ui.horizontal(|ui| {
                            if ui
                                .add(egui::Button::new(
                                    egui::RichText::new("🗑")
                                        .color(egui::Color32::from_rgb(200, 100, 100)),
                                ))
                                .clicked()
                            {
                                instance_to_delete = Some(instance_idx);
                            }
                            if instance_config.configurable_ui(ui, ctx, scene_edits) {
                                let new_config = instance_config.clone();
                                let new_config_id = new_config.id();
                                scene_edits.insert(
                                    new_config_id,
                                    Box::new(move |scene: &mut Scene| {
                                        scene.update_shape(new_config_id, new_config.into())
                                    }),
                                );
                            }
                        });
                        ui.separator();
                    }

                    if ui.button("➕ ⬟").on_hover_text("Add an instance").clicked() {
                        let new_instance = InstanceConfig::default();
                        let aggregate_config_id = self.id();
                        let new_instance_clone = new_instance.clone();
                        self.instances.push(new_instance);
                        scene_edits.insert(
                            new_instance_clone.id(),
                            Box::new(move |scene: &mut Scene| {
                                scene.add_instance(new_instance_clone, aggregate_config_id)
                            }),
                        );
                    }
                });

                if let Some(idx) = instance_to_delete {
                    let instance_id = self.instances.remove(idx).id();
                    scene_edits.insert(
                        instance_id,
                        Box::new(move |scene: &mut Scene| scene.remove_shape(instance_id)),
                    );
                }
            });
            false
        }
    }
}
