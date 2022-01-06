use crate::{
    accel::{ShapeAccelInterface, *},
    base::{
        bbox::Bbox3f,
        configparsing::{Configurable, TnkiConfigId},
        frame::Frame,
        ray::{Ray, ShadowRay},
        records::ItsRecord,
        transform::{Transform3, Transform3Config},
        Float,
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
    /// The transformation associated with the aggregate shape
    object_to_world: Transform3,
    /// The acceleration data-structure used by the aggregated shapes
    accel: ShapeAccel,
    /// The configuration id associated with this shape
    config_id: TnkiConfigId,
}

gen_struct_config!(AggregateConfig for Aggregate, {
    to_world: Transform3Config = Transform3Config::default(),
    accel : Box<ShapeAccelConfig> = Box::new(ShapeAccelConfig::KdTree(KdTreeConfig::default())),
    instances : Vec<InstanceConfig> = Vec::new(),
});

impl Aggregate {
    pub fn new(config: AggregateConfig) -> Self {
        let config_id = config.id();
        let accel = (*config.accel).into();

        // The acceleration data-structure is build when the scene is initialised
        Aggregate {
            object_to_world: config.to_world.into(),
            accel,
            config_id,
        }
    }

    pub fn update_with(&mut self, config: AggregateConfig) {
        assert_eq!(self.config_id(), config.id());
        self.object_to_world = config.to_world.into();
    }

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

    fn effective_prim_num(&self, _scene: &Scene) -> usize {
        todo!()
    }

    fn ray_intersect<'a, 'b>(
        &'a self,
        idx: PrimIdx,
        ray: &'b Ray,
        scene: &'a Scene,
    ) -> Option<ItsRecord> {
        assert_eq!(idx, 0);

        let transformed_ray = self.object_to_world.inverse() * ray;
        let mut hit = self.accel.ray_intersect(&transformed_ray, scene);

        if let Some(rec) = &mut hit {
            rec.pos = self.object_to_world * rec.pos;

            rec.wi = self.object_to_world * rec.wi;

            rec.dpdu = self.object_to_world * rec.dpdu;
            rec.dpdv = self.object_to_world * rec.dpdv;
            let sh_n = self.object_to_world.transform_normal(&rec.sh_frame.n);
            rec.sh_frame = Frame::from_n_dpdu(sh_n, rec.dpdu);

            let geo_n = self.object_to_world.transform_normal(&rec.geo_frame.n);
            rec.geo_frame = Frame::from_n_dpdu(geo_n, rec.dpdu);
        }
        hit
    }

    fn shadow_ray_intersect(&self, idx: PrimIdx, ray: &ShadowRay, scene: &Scene) -> bool {
        assert_eq!(idx, 0);
        let transformed_ray = self.object_to_world.inverse() * ray;
        self.accel.shadow_ray_intersect(&transformed_ray, scene)
    }

    fn bbox(&self, _idx: PrimIdx, _time_start: Float, _time_end: Float) -> Bbox3f {
        let aggregate_bbox = self.accel.bbox();
        // To compute the transformed bounding box we need to transform each point of the bbox
        let mut transformed_bbox =
            Bbox3f::new_collapsed(self.object_to_world * aggregate_bbox.corner(0));
        for i in 1..8 {
            transformed_bbox.expand_with(&(self.object_to_world * aggregate_bbox.corner(i)));
        }

        return transformed_bbox;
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
    use crate::{base::configparsing::ui::ConfigurableUi, scene::SceneEdit};

    impl ConfigurableUi for AggregateConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut should_update = false;
            egui::CollapsingHeader::new(format!("Aggregate"))
                .id_source(self.id)
                .show(ui, |ui| {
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

                        for (instance_idx, instance_config) in self.instances.iter_mut().enumerate()
                        {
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
                                            scene.update_shape(
                                                new_config_id,
                                                new_config.into(),
                                                false,
                                            )
                                        }),
                                    );
                                }
                            });
                            ui.separator();
                        }

                        if ui.button("➕ ⬟").on_hover_text("Add an instance").clicked() 
                        {
                            let new_instance = InstanceConfig::default();
                            let aggregate_config_id = self.id();
                            let new_instance_clone = new_instance.clone();
                            self.instances.push(new_instance);
                            scene_edits.insert(
                                new_instance_clone.id(),
                                Box::new(move |scene: &mut Scene| {
                                    scene.add_instance(
                                         new_instance_clone,
                                        aggregate_config_id, 
                                    )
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

            if should_update {
                let new_config = self.clone();
                let new_config_id = self.id();
                scene_edits.insert(
                    new_config_id,
                    Box::new(move |scene: &mut Scene| {
                        scene.update_shape(new_config_id, new_config.into(), false)
                    }),
                );
            }
            false
        }
    }
}
