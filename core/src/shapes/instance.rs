use crate::{
    accel::{ShapeKey, ShapeMap},
    base::{
        bbox::Bbox3f,
        configparsing::{Configurable, TnkiConfigId},
        frame::Frame,
        ray::{Ray, ShadowRay},
        records::ItsRecord,
        transform::{Transform3, Transform3Config},
        Float,
    },
    bsdfs::BsdfConfig,
    gen_struct_config,
    lighthierarchy::EmitterKey,
    scene::{BsdfKey, Scene},
};
use core::panic;
use std::fmt::Debug;

use crate::shapes::{PrimIdx, ShapeInterface};

use super::Shape;

use slotmap::Key;

/// An instance of a shape
#[derive(Clone)]
pub struct Instance {
    shape: ShapeKey,
    object_to_world: Transform3,
    /// An optional bsdf that replaces the underlying shape's bsdf
    opt_bsdf: Option<BsdfKey>,
    config_id: TnkiConfigId,
}

gen_struct_config!(InstanceConfig for Instance, {
    to_world: Transform3Config = Transform3Config::default(),
    bsdf: Option<BsdfConfig> = None,
    #[serde(skip)]
    shape : ShapeKey = ShapeKey::null(),
});

impl From<InstanceConfig> for Instance {
    fn from(config: InstanceConfig) -> Instance {
        let config_id = config.id();

        assert!(
            config.shape != ShapeKey::null(),
            "Invalid shape key! Instances can only be instantiated from an Aggregate",
        );

        Instance {
            shape: config.shape,
            object_to_world: config.to_world.into(),
            opt_bsdf: None,
            config_id,
        }
    }
}

impl Instance {
    pub fn ray_intersect_instance<'a, 'b>(
        &'a self,
        ray: &'b Ray,
        scene: &'a Scene,
    ) -> Option<ItsRecord<'a>> {
        let transformed_ray = self.object_to_world.inverse() * ray;
        let mut hit = scene
            .shape(self.shape)
            .ray_intersect(0, &transformed_ray, scene);

        if let Some(rec) = &mut hit {
            rec.pos = self.object_to_world * rec.pos;

            rec.wi = self.object_to_world * rec.wi;

            rec.dpdu = self.object_to_world * rec.dpdu;
            rec.dpdv = self.object_to_world * rec.dpdv;
            let sh_n = self.object_to_world.transform_normal(&rec.sh_frame.n);
            rec.sh_frame = Frame::from_n_dpdu(sh_n, rec.dpdu);

            let geo_n = self.object_to_world.transform_normal(&rec.geo_frame.n);
            rec.geo_frame = Frame::from_n_dpdu(geo_n, rec.dpdu);

            if let Some(bsdf) = self.opt_bsdf {
                rec.bsdf = scene.bsdf(bsdf);
            }
        }
        hit
    }

    pub fn shadow_ray_intersect_instance(&self, ray: &ShadowRay, scene: &Scene) -> bool {
        let transformed_ray = self.object_to_world.inverse() * ray;
        scene
            .shape(self.shape)
            .shadow_ray_intersect(0, &transformed_ray, scene)
    }

    pub fn bbox_instance(
        &self,
        time_start: Float,
        time_end: Float,
        shape_map: &ShapeMap,
    ) -> Bbox3f {
        let aggregate_bbox = shape_map[self.shape].bbox(0, time_start, time_end);
        // To compute the transformed bounding box we need to transform each point of the bbox
        let mut transformed_bbox =
            Bbox3f::new_collapsed(self.object_to_world * aggregate_bbox.corner(0));
        for i in 1..8 {
            transformed_bbox.expand_with(&(self.object_to_world * aggregate_bbox.corner(i)));
        }

        return transformed_bbox;
    }

    pub fn shape(&self) -> ShapeKey {
        self.shape
    }
}

impl ShapeInterface for Instance {
    fn stored_prim_num(&self) -> usize {
        1
    }

    fn effective_prim_num(&self, scene: &Scene) -> usize {
        match scene.shape(self.shape) {
            Shape::Instance(instance) => instance.effective_prim_num(scene),
            Shape::Aggregate(group) => group.effective_prim_num(scene),
            shape => shape.stored_prim_num(),
        }
    }

    fn set_bsdf(&mut self, bsdf: BsdfKey) {
        if bsdf != BsdfKey::null() {
            self.opt_bsdf = Some(bsdf)
        } else {
            self.opt_bsdf = None
        }
    }

    fn bsdf_key(&self) -> BsdfKey {
        if let Some(bsdf_key) = self.opt_bsdf {
            bsdf_key
        } else {
            BsdfKey::null()
        }
    }

    fn ray_intersect(&self, _idx: PrimIdx, _ray: &Ray, _scene: &Scene) -> Option<ItsRecord> {
        panic!("ray_intersect not available for instances use ray_intersect_instance instead");
    }

    fn shadow_ray_intersect(&self, _idx: PrimIdx, _ray: &ShadowRay, _scene: &Scene) -> bool {
        panic!("shadow_ray_intersect not available for instances use shadow_ray_intersect_instance instead");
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

impl Debug for Instance {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "Instance of [ {:?} ]", &self.shape,)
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

    impl UpdateWith<InstanceConfig> for Instance {
        fn update_with(&mut self, config: InstanceConfig) {
            if self.config_id != config.id() {
                debug!("Updating from a configurable with a distinct id!");
            }
            self.object_to_world = config.to_world.into();
        }
    }

    impl ConfigurableUi for InstanceConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut update_parent = false;
            egui::CollapsingHeader::new("Instance")
                .id_source(self.id)
                .show(ui, |ui| {
                    ui.group(|ui| {
                        ui.colored_label(
                            egui::Color32::from_rgb(100, 150, 250),
                            "\tobject_to_world",
                        );
                        ui.add_space(-4.0);
                        ui.separator();
                        ui.vertical(|ui| {
                            if self.to_world.configurable_ui(ui, ctx, scene_edits) {
                                update_parent = true;
                            }
                        });
                    });

                    ui.add_space(4.0);

                    if let Some(bsdf) = &mut self.bsdf {
                        ui.add_space(4.0);

                        let mut remove_bsdf = false;
                        ui.group(|ui| {
                            ui.colored_label(egui::Color32::from_rgb(100, 150, 250), "\tbsdf");
                            ui.add_space(-4.0);
                            ui.separator();
                            ui.vertical(|ui| {
                                if bsdf.configurable_ui(ui, ctx, scene_edits) {
                                    update_parent = true;
                                }
                            });
                            if ui
                                .add(egui::Button::new(
                                    egui::RichText::new("🗑")
                                        .color(egui::Color32::from_rgb(200, 100, 100)),
                                ))
                                .on_hover_text("Remove the bsdf")
                                .clicked()
                            {
                                remove_bsdf = true;
                            }
                        });
                        if remove_bsdf {
                            self.bsdf = None;
                            update_parent = true;
                        }
                    } else {
                        if ui
                            .button("➕ 🌑")
                            .on_hover_text("Add a bsdf override")
                            .clicked()
                        {
                            self.bsdf = Some(BsdfConfig::default());
                            update_parent = true;
                        }
                    }
                });

            update_parent
        }
    }
}
