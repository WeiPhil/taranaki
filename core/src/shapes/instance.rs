use crate::{
    accel::{ShapeKey, ShapeSlab},
    base::{
        bbox::Bbox3f,
        configparsing::{Configurable, TnkiConfigId},
        frame::Frame,
        ray::{Ray, ShadowRay},
        records::ItsRecord,
        transform::{Transform3, Transform3Config},
        Float,
    },
    bsdfs::{Bsdf, BsdfConfig},
    gen_struct_config,
    scene::Scene,
};
use core::panic;
use std::fmt::Debug;

use crate::shapes::{PrimIdx, ShapeInterface};

use super::Shape;

/// An instance of a shape
#[derive(Clone)]
pub struct Instance {
    shape: ShapeKey,
    object_to_world: Transform3,
    /// An optional bsdf that replaces the underlying shape's bsdf
    opt_bsdf: Option<Bsdf>,
    config_id: TnkiConfigId,
}

gen_struct_config!(InstanceConfig for Instance, {
    to_world: Transform3Config = Transform3Config::default(),
    bsdf: Option<BsdfConfig> = None,
    #[serde(skip)]
    shape : ShapeKey = std::usize::MAX,
});

impl Instance {
    pub fn new(config: InstanceConfig) -> Instance {
        let config_id = config.id();
        let mut opt_bsdf = None;
        if let Some(bsdf) = config.bsdf {
            opt_bsdf = Some(bsdf.into())
        }
        assert!(
            config.shape != std::usize::MAX,
            "Invalid shape key! Instances can only be instantiated from an Aggregate",
        );

        Instance {
            shape: config.shape,
            object_to_world: config.to_world.into(),
            opt_bsdf,
            config_id,
        }
    }

    pub fn ray_intersect_instance<'a, 'b>(
        &'a self,
        idx: PrimIdx,
        ray: &'b Ray,
        shapes: &'a ShapeSlab,
    ) -> Option<ItsRecord<'a>> {
        let transformed_ray = self.object_to_world.inverse() * ray;
        let mut hit = unsafe {
            shapes
                .get_unchecked(self.shape)
                .ray_intersect(idx, &transformed_ray)
        };

        if let Some(rec) = &mut hit {
            rec.pos = self.object_to_world * rec.pos;

            rec.wi = self.object_to_world * rec.wi;

            rec.dpdu = self.object_to_world * rec.dpdu;
            rec.dpdv = self.object_to_world * rec.dpdv;
            let sh_n = self.object_to_world.transform_normal(&rec.sh_frame.n);
            rec.sh_frame = Frame::from_n_dpdu(sh_n, rec.dpdu);

            let geo_n = self.object_to_world.transform_normal(&rec.geo_frame.n);
            rec.geo_frame = Frame::from_n_dpdu(geo_n, rec.dpdu);

            if let Some(bsdf) = self.opt_bsdf.as_ref() {
                rec.bsdf = bsdf;
            }
        }
        hit
    }

    pub fn shadow_ray_intersect_instance(
        &self,
        idx: PrimIdx,
        ray: &ShadowRay,
        shapes: &ShapeSlab,
    ) -> bool {
        let transformed_ray = self.object_to_world.inverse() * ray;
        shapes[self.shape].shadow_ray_intersect(idx, &transformed_ray)
    }

    pub fn bbox_instance(
        &self,
        idx: PrimIdx,
        time_start: Float,
        time_end: Float,
        shapes: &ShapeSlab,
    ) -> Bbox3f {
        let aggregate_bbox = shapes[self.shape].bbox(idx, time_start, time_end);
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

    fn bsdf_mut(&mut self) -> &mut Bsdf {
        if let Some(bsdf) = self.opt_bsdf.as_mut() {
            bsdf
        } else {
            unimplemented!()
        }
    }

    fn bsdf(&self) -> &Bsdf {
        if let Some(bsdf) = self.opt_bsdf.as_ref() {
            bsdf
        } else {
            unimplemented!()
        }
    }

    fn ray_intersect(&self, _idx: PrimIdx, _ray: &Ray) -> Option<ItsRecord> {
        panic!("ray_intersect not available for instances use ray_intersect_instance instead");
    }

    fn shadow_ray_intersect(&self, _idx: PrimIdx, _ray: &ShadowRay) -> bool {
        panic!("shadow_ray_intersect not available for instances use shadow_ray_intersect_instance instead");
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
    use crate::{base::configparsing::ui::ConfigurableUi, scene::SceneEdit};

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
                        ui.group(|ui| {
                            ui.colored_label(egui::Color32::from_rgb(100, 150, 250), "\tbsdf");
                            ui.add_space(-4.0);
                            ui.separator();
                            bsdf.configurable_ui(ui, ctx, scene_edits);
                        });
                    }
                });

            update_parent
        }
    }
}
