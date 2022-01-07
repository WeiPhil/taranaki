use crate::base::configparsing::{Configurable, TnkiConfigId, UpdateWith};
use crate::base::spectrum::SpectralPdf;
use crate::emitters::EmitterConfig;
use crate::mediums::Medium;
use crate::scene::BsdfKey;
use crate::{base::ray::ShadowRay, bsdfs::DiffuseConfig};
use crate::{
    base::{
        bbox::Bbox3f,
        frame::Frame,
        ray::Ray,
        records::{DirectLightRecord, ItsRecord, Measure, PositionRecord},
        transform::{Transform3, Transform3Config},
        vector::*,
        Float,
    },
    bsdfs::BsdfConfig,
    emitters::Emitter,
    gen_struct_config,
    lighthierarchy::EmitterKey,
    scene::Scene,
    shapes::{PrimIdx, ShapeInterface, ShapeRef},
};
use slotmap::Key;

use std::fmt::Debug;

/// A [-1,1] x [-1,1] rectangle on the xz plane  
#[derive(Clone)]
pub struct Rectangle {
    bsdf: BsdfKey,
    emitter: Option<EmitterKey>,
    /// Shears not allowed TODO: check for shears
    object_to_world: Transform3,
    world_to_object: Transform3,
    /// The surface area of the rectangle
    area: Float,
    /// The inverse of the surface area of the rectangle
    inv_area: Float,
    /// The frame for the rectangle
    frame: Frame,
    /// Partial derivative of the intersection point with respect to the u-parameterization of the surface
    dpdu: Vector3f,
    /// Partial derivative of the intersection point with respect to the v-parameterization of the surface
    dpdv: Vector3f,
    config_id: TnkiConfigId,
}

gen_struct_config!(RectangleConfig for Rectangle, {
    bsdf: BsdfConfig = BsdfConfig::from(DiffuseConfig::default()),
    emitter : Option<EmitterConfig> = None,
    to_world: Transform3Config = Transform3Config::default(),
});

impl From<RectangleConfig> for Rectangle {
    fn from(config: RectangleConfig) -> Rectangle {
        let config_id = config.id();
        let object_to_world: Transform3 = config.to_world.into();
        let world_to_object: Transform3 = object_to_world.inverse();

        let dpdu = object_to_world * Vector3f::new(2.0, 0.0, 0.0);
        let dpdv = object_to_world * Vector3f::new(0.0, 0.0, 2.0);

        let area = dpdu.norm() * dpdv.norm();
        let inv_area = 1.0 / area;

        // We precalculate the frame as it never changes and store it
        let n: Normal3f = object_to_world.transform_normal(&Normal3f::new(0.0, 1.0, 0.0));
        let frame = Frame {
            s: dpdu.normalize(),
            t: dpdv.normalize(),
            n: n.normalize(),
        };

        Rectangle {
            bsdf: BsdfKey::null(),
            emitter: None,
            object_to_world,
            world_to_object,
            area,
            inv_area,
            frame,
            dpdu,
            dpdv,
            config_id,
        }
    }
}
impl UpdateWith<RectangleConfig> for Rectangle {}

impl ShapeInterface for Rectangle {
    fn stored_prim_num(&self) -> usize {
        1
    }

    fn effective_prim_num(&self, _scene: &Scene) -> usize {
        1
    }

    fn ray_intersect<'a, 'b>(
        &'a self,
        _idx: PrimIdx,
        ray: &'b Ray,
        scene: &'a Scene,
    ) -> Option<ItsRecord> {
        // Transform ray from world to object coordinates
        let local_ray = self.world_to_object * ray;

        let t = -local_ray.origin.y / local_ray.dir.y;

        if t < local_ray.min_t || t > local_ray.max_t {
            return None;
        }

        let local_p = local_ray.at(t);

        if local_p.x.abs() > 1.0 || local_p.z.abs() > 1.0 {
            return None;
        }

        let uv = 0.5 * (local_p.xz() + Vector2f::repeat(1.0));

        // Both the shading and geometric frame are equivalent for rectangles
        let sh_frame = self.frame.clone();
        let geo_frame = self.frame.clone();

        #[cfg(feature = "rgb")]
        {
            Some(ItsRecord::new(
                sh_frame.to_local(&-ray.dir),
                t,
                ray.at(t),
                geo_frame,
                sh_frame,
                uv,
                self.dpdu,
                self.dpdv,
                scene.bsdf(self.bsdf),
                ShapeRef::Rectangle(self),
            ))
        }
        #[cfg(feature = "spectral")]
        {
            Some(ItsRecord::new(
                sh_frame.to_local(&-ray.dir),
                t,
                ray.at(t),
                geo_frame,
                sh_frame,
                uv,
                self.dpdu,
                self.dpdv,
                scene.bsdf(self.bsdf),
                ShapeRef::Rectangle(&self),
                ray.wavelengths.clone(),
            ))
        }
    }

    fn shadow_ray_intersect(&self, _idx: PrimIdx, ray: &ShadowRay, _scene: &Scene) -> bool {
        // Transform ray from world to object coordinates
        let local_ray = self.world_to_object * ray;

        let t = -local_ray.origin.y / local_ray.dir.y;

        if t < local_ray.min_t || t > local_ray.max_t {
            return false;
        }

        let local_p = local_ray.at(t);

        local_p.x.abs() <= 1.0 && local_p.z.abs() <= 1.0
    }

    fn bbox(&self, _idx: PrimIdx, _time_start: Float, _time_end: Float) -> Bbox3f {
        let mut bbox = Bbox3f::new_collapsed(self.object_to_world * Point3f::new(-1.0, 0.0, -1.0));
        bbox.expand_with(&(self.object_to_world * Point3f::new(1.0, 0.0, 1.0)));
        bbox.expand_with(&(self.object_to_world * Point3f::new(1.0, 0.0, -1.0)));
        bbox.expand_with(&(self.object_to_world * Point3f::new(-1.0, 0.0, 1.0)));
        // An epsilon height is added to the bounding box to avoid 0-volume-axis-aligned
        // bounding box issues in the acceleration data-structure
        bbox.expand_with(&(self.object_to_world * Point3f::new(0.0, 1e-6, 0.0)));
        bbox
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

    fn set_emitter(&mut self, emitter: Option<EmitterKey>) {
        self.emitter = emitter
    }

    fn set_bsdf(&mut self, bsdf: BsdfKey) {
        self.bsdf = bsdf;
    }

    fn bsdf_key(&self) -> BsdfKey {
        self.bsdf
    }

    fn inverse_area(&self) -> Float {
        self.inv_area
    }

    fn area(&self) -> Float {
        self.area
    }

    fn medium(&self) -> Option<&Medium> {
        None
    }

    fn medium_mut(&mut self) -> Option<&mut Medium> {
        None
    }

    fn config_id(&self) -> TnkiConfigId {
        self.config_id
    }

    fn sample_position(&self, sample: Vector2f) -> PositionRecord {
        // Sample a position in [-1,1] x [-1,1] and apply the transformation to world
        let pos =
            self.object_to_world * Point3f::new(2.0 * sample.x - 1.0, 0.0, 2.0 * sample.y - 1.0);
        PositionRecord::new(pos, self.frame.n)
            .with_measure(Measure::Area)
            .with_pdf(self.inv_area)
    }

    fn pdf_position(&self, pos_sample: &mut PositionRecord) -> Float {
        pos_sample.pdf = self.inv_area;
        pos_sample.measure = Measure::Area;
        self.inv_area
    }

    fn sample_direct(&self, rec: &mut DirectLightRecord, sample: Vector2f) {
        // This is identical to the trianglemesh sample_direct for now
        let mut emit_pos_rec = self.sample_position(sample);

        let dir: Vector3f = emit_pos_rec.pos - rec.ref_its.pos;

        let norm_squared = dir.norm_squared();
        rec.dist = Some(norm_squared.sqrt());
        rec.dir = Some(dir / rec.dist.unwrap());

        // We convert the pdf to solid angle measure giving one of the cosine factor (cos_theta_o)
        // of the geometric term, the other cosine factor is always embeded in the bsdf
        // sampling (which returns eval/pdf * cos_theta_i)
        debug_assert_eq!(emit_pos_rec.measure, Measure::Area);

        let abs_cos_theta = ((rec.dir.unwrap()).dot(&emit_pos_rec.n)).abs();
        let measure_factor = if abs_cos_theta != 0.0 {
            norm_squared / abs_cos_theta
        } else {
            0.0
        };
        emit_pos_rec.pdf *= measure_factor;

        rec.pdf = SpectralPdf::from(emit_pos_rec.pdf);
        rec.emit_pos_rec = Some(emit_pos_rec);
        rec.measure = Measure::SolidAngle;
    }

    fn pdf_direct(&self, rec: &DirectLightRecord) -> Float {
        // This is identical to the trianglemesh pdf_direct for now
        let mut emit_pos_rec = rec.emit_pos_rec.clone().unwrap();

        let pdf = self.pdf_position(&mut emit_pos_rec);
        let dist = rec.dist.unwrap();

        // We convert the pdf to solid angle measure giving one of the cosine factor (cos_theta_o)
        // of the geometric term, the other cosine factor is always embeded in the bsdf
        // sampling (which returns eval/pdf * cos_theta_i)
        if rec.measure == Measure::SolidAngle {
            let abs_cos_theta = ((rec.dir.unwrap()).dot(&emit_pos_rec.n)).abs();
            let measure_factor = if abs_cos_theta != 0.0 {
                (dist * dist) / abs_cos_theta
            } else {
                0.0
            };
            pdf * measure_factor
        } else if rec.measure == Measure::Area {
            pdf
        } else {
            panic!("Can't convert the pdf to {:?}", rec.measure);
        }
    }
}

impl Debug for Rectangle {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "Rectangle [ bsdf = {:?}
            bbox = {:?} ]",
            self.bsdf,
            self.bbox(0, 0.0, 0.0),
        )
    }
}

#[cfg(feature = "gui")]
mod gui {

    use std::collections::HashMap;

    use super::*;
    use crate::{
        base::configparsing::ui::ConfigurableUi,
        emitters::{area::AreaConfig, collimated::CollimatedConfig},
        scene::SceneEdit,
    };

    #[derive(PartialEq)]
    enum AddEmitterType {
        None,
        Area,
        Collimated,
    }

    impl ConfigurableUi for RectangleConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut should_update = false;
            let emitter = if self.emitter.is_none() {
                ""
            } else {
                " emitter"
            };
            egui::CollapsingHeader::new(format!("Rectangle{}", emitter))
                .id_source(self.id)
                .show(ui, |ui| {
                    ui.group(|ui| {
                        ui.colored_label(egui::Color32::from_rgb(100, 150, 250), "\tbsdf");
                        ui.add_space(-4.0);
                        ui.separator();
                        self.bsdf.configurable_ui(ui, ctx, scene_edits);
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

                    if let Some(emitter_config) = &mut self.emitter {
                        let mut remove_emitter = false;
                        ui.group(|ui| {
                            ui.colored_label(egui::Color32::from_rgb(100, 150, 250), "\temitter");
                            ui.add_space(-4.0);
                            ui.separator();

                            ui.horizontal(|ui| {
                                if ui
                                    .add(egui::Button::new(
                                        egui::RichText::new("🗑")
                                            .color(egui::Color32::from_rgb(200, 100, 100)),
                                    ))
                                    .on_hover_text("Remove the associated emitter")
                                    .clicked()
                                {
                                    remove_emitter = true;
                                }
                                emitter_config.configurable_ui(ui, ctx, scene_edits);
                            });
                        });
                        if remove_emitter {
                            self.emitter = None;
                            let config_id = self.id();
                            scene_edits.insert(
                                config_id,
                                Box::new(move |scene: &mut Scene| {
                                    scene.remove_emitter_from_shape(config_id)
                                }),
                            );
                        }
                    } else {
                        let mut emitter_add = AddEmitterType::None;

                        egui::ComboBox::from_id_source(format!(
                            "combobox_add_emitter_{:?}",
                            self.id()
                        ))
                        .selected_text(format!("\t{:^24}", "➕ 💡"))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut emitter_add,
                                AddEmitterType::Area,
                                "Area Emitter",
                            );
                            ui.selectable_value(
                                &mut emitter_add,
                                AddEmitterType::Collimated,
                                "Collimated Emitter",
                            );
                        });

                        let emitter_config_add = match emitter_add {
                            AddEmitterType::Area => {
                                Some(EmitterConfig::Area(AreaConfig::default()))
                            }
                            AddEmitterType::Collimated => {
                                Some(EmitterConfig::Collimated(CollimatedConfig::default()))
                            }
                            AddEmitterType::None => None,
                        };

                        if let Some(new_emitter_config) = emitter_config_add {
                            let new_emitter_config_clone = new_emitter_config.clone();
                            self.emitter = Some(new_emitter_config);
                            let config_id = self.id();
                            scene_edits.insert(
                                config_id,
                                Box::new(move |scene: &mut Scene| {
                                    scene.add_emitter(new_emitter_config_clone, Some(config_id))
                                }),
                            );
                        }
                    }
                });

            if should_update {
                let new_config = self.clone();
                let new_config_id = new_config.id();
                scene_edits.insert(
                    new_config_id,
                    Box::new(move |scene: &mut Scene| {
                        scene.update_shape(new_config_id, new_config.into())
                    }),
                );
            }
            false
        }
    }
}
