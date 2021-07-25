use crate::{
    base::{
        bbox::Bbox3f,
        configparsing::{Configurable, TnkiConfigId},
        frame::Frame,
        ray::{Ray, ShadowRay},
        records::{DirectLightRecord, ItsRecord, PositionRecord},
        transform::{Transform3, Transform3Config},
        vector::Vector2f,
        Float,
    },
    bsdfs::{Bsdf, BsdfConfig},
    emitters::Emitter,
    gen_struct_config,
    mediums::Medium,
    scene::{EmitterKey, Scene, ShapeKey, ShapeSlab},
};
use core::panic;
use std::fmt::Debug;

use crate::shapes::{PrimIdx, ShapeInterface, ShapeRef};

/// An instance of a shape
#[derive(Clone)]
pub struct Instance {
    pub shape: ShapeKey,
    emitter: Option<EmitterKey>,
    object_to_world: Transform3,
    /// An optional bsdf that replaces the underlying shape's bsdf
    opt_bsdf: Option<Bsdf>,
    config_id: TnkiConfigId,
}

gen_struct_config!(InstanceConfig for Instance, {
    to_world: Transform3Config where "default_to_world" = Transform3Config::default(),
    bsdf: Option<BsdfConfig> where "default_bsdf" = None,
    #[serde(skip)]
    shape : ShapeKey where "default_shape" = std::usize::MAX,
    #[serde(skip)]
    emitter : Option<EmitterKey> where "default_emitter" = None,
});

impl Instance {
    pub fn new(config: InstanceConfig) -> Instance {
        let config_id = config.id();
        let mut opt_bsdf = None;
        if let Some(bsdf) = config.bsdf {
            opt_bsdf = Some(bsdf.into())
        }

        Instance {
            shape: config.shape,
            emitter: config.emitter,
            object_to_world: config.to_world.into(),
            opt_bsdf,
            config_id,
        }
    }

    pub fn ray_intersect_shape_instance<'a, 'b>(
        &'a self,
        ray: &'b Ray,
        shapes: &'a ShapeSlab,
    ) -> Option<ItsRecord> {
        let transformed_ray = self.object_to_world.inverse() * ray;
        let mut hit = unsafe {
            shapes
                .get_unchecked(self.shape)
                .ray_intersect_shape(&transformed_ray)
        };

        if let Some(rec) = &mut hit {
            // change reference to current instance
            rec.shape = ShapeRef::Instance(self);
            rec.pos = self.object_to_world * rec.pos;

            rec.dpdu = self.object_to_world * rec.dpdu;
            rec.dpdv = self.object_to_world * rec.dpdv;
            let sh_n = self.object_to_world.transform_normal(&rec.sh_frame.n);
            rec.sh_frame = Frame::from_n_dpdu(sh_n, rec.dpdu);

            let geo_n = self.object_to_world.transform_normal(&rec.geo_frame.n);
            rec.geo_frame = Frame::from_n_dpdu(geo_n, rec.dpdu);

            rec.wi = self.object_to_world * rec.wi;

            if let Some(bsdf) = &self.opt_bsdf {
                rec.bsdf = bsdf;
            }
        }
        hit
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
    ) -> Option<Bbox3f> {
        if let Some(bbox) = &mut shapes[self.shape].bbox(idx, time_start, time_end) {
            // To compute the transformed bounding box we need to transform each point of the bbox
            let mut transformed_bbox: Bbox3f =
                Bbox3f::new_collapsed(self.object_to_world * bbox.corner(0));
            for i in 1..8 {
                transformed_bbox.expand_with(&(self.object_to_world * bbox.corner(i)));
            }

            return Some(transformed_bbox);
        }
        None
    }
}

impl ShapeInterface for Instance {
    fn get_num_primitives(&self) -> usize {
        panic!("get_num_primitives not available for instances use get_num_primitives_instance instead");
    }

    /// TEMPORARY BRUTEFORCE METHOD FOR SHAPE INTERSECTION IN VOLUMES OR DEBUGGING
    fn ray_intersect_shape(&self, _ray: &Ray) -> Option<ItsRecord> {
        panic!("ray_intersect_shape not available for instances use ray_intersect_shape_instance instead");
    }

    fn ray_intersect(&self, _idx: PrimIdx, _ray: &Ray) -> Option<ItsRecord> {
        panic!("ray_intersect not available for instances use ray_intersect_instance instead");
    }

    fn shadow_ray_intersect(&self, _idx: PrimIdx, _ray: &ShadowRay) -> bool {
        panic!("shadow_ray_intersect not available for instances use shadow_ray_intersect_instance instead");
    }

    fn bbox(&self, _idx: PrimIdx, _time_start: Float, _time_end: Float) -> Option<Bbox3f> {
        panic!("bbox not available for instances use bbox_instance instead");
    }

    fn is_emitter(&self) -> bool {
        self.emitter.is_some()
    }

    fn emitter_key(&self) -> Option<EmitterKey> {
        self.emitter
    }

    fn emitter<'a, 'b>(&'a self, scene: &'b Scene) -> Option<&'b Emitter> {
        self.emitter.map(|key| scene.emitter(key))
    }

    fn set_emitter(&mut self, _key: Option<EmitterKey>) {
        panic!("Cannot use `set_emitter` through instances")
    }

    fn inverse_area(&self) -> Float {
        panic!("Cannot use `inverse_area` through instances")
    }

    fn area(&self) -> Float {
        panic!("Cannot use `area` through instances")
    }

    fn bsdf(&self) -> &Bsdf {
        if let Some(bsdf) = self.opt_bsdf.as_ref() {
            bsdf
        } else {
            todo!("cannot retrieve bsdf from underlying shape yet")
        }
    }

    fn bsdf_mut(&mut self) -> &mut Bsdf {
        if let Some(bsdf) = self.opt_bsdf.as_mut() {
            bsdf
        } else {
            todo!("cannot retrieve bsdf from underlying shape yet")
        }
    }

    fn medium(&self) -> Option<&Medium> {
        panic!("Cannot use `medium` through instances")
    }

    fn medium_mut(&mut self) -> Option<&mut Medium> {
        panic!("Cannot use `medium` through instances")
    }

    fn config_id(&self) -> TnkiConfigId {
        self.config_id
    }

    fn sample_position(&self, _sample: Vector2f) -> PositionRecord {
        panic!("Cannot use `sample_position` through instances")
    }

    fn pdf_position(&self, _pos_rec: &mut PositionRecord) -> Float {
        panic!("Cannot use `pdf_position` through instances")
    }

    fn sample_direct(&self, _direct_light_rec: &mut DirectLightRecord, _sample: Vector2f) {
        panic!("Cannot use `sample_direct` through instances")
    }

    fn pdf_direct(&self, _direct_light_rec: &DirectLightRecord) -> Float {
        panic!("Cannot use `pdf_direct` through instances")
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

            false
        }
    }
}
