use slotmap::Key;

use crate::base::configparsing::Configurable;
use crate::base::configparsing::TnkiConfigId;
use crate::base::configparsing::UpdateWith;
use crate::base::spectrum::SpectralPdf;
use crate::gen_struct_config;
use crate::mediums::{Medium, MediumConfig};
use crate::scene::BsdfKey;
use crate::{base::ray::ShadowRay, emitters::EmitterConfig};
use crate::{
    base::{
        bbox::Bbox3f,
        frame::Frame,
        ray::Ray,
        records::{DirectLightRecord, ItsRecord, Measure, PositionRecord},
        transform::{Transform3, Transform3Config},
        vector::*,
        Float, *,
    },
    bsdfs::{BsdfConfig, DiffuseConfig},
    emitters::Emitter,
    lighthierarchy::EmitterKey,
    scene::Scene,
    shapes::{PrimIdx, ShapeInterface, ShapeRef},
};
use std::fmt::Debug;

#[derive(Clone)]
pub struct Sphere {
    /// Center of the sphere after applying transformations
    center: Point3f,
    /// Radius of the sphere after applying transformations
    radius: Float,
    /// Bsdf used by the shape
    bsdf: BsdfKey,
    /// Optional associated emitter
    emitter: Option<EmitterKey>,
    /// Non-uniform scales not allowed TODO: check for nonuniform scales
    world_to_object: Transform3,
    /// Object to world transform
    object_to_world: Transform3,
    /// The surface area of the sphere
    area: Float,
    /// The inverse of the surface area of the sphere
    inv_area: Float,
    /// An interior medium associated with the sphere
    medium: Option<Medium>,
    config_id: TnkiConfigId,
}

gen_struct_config!(SphereConfig for Sphere, {
    center: Point3f = Point3f::origin(),
    radius: Float = 1.0,
    bsdf: BsdfConfig = BsdfConfig::from(DiffuseConfig::default()),
    emitter : Option<EmitterConfig> = None,
    to_world: Transform3Config = Transform3Config::default(),
    medium : Option<MediumConfig> = None,
});

impl From<SphereConfig> for Sphere {
    fn from(config: SphereConfig) -> Sphere {
        let config_id = config.id();
        let translation = Transform3::translation(config.center.coords);

        let mut object_to_world = Transform3::from(config.to_world);

        let mut radius = (object_to_world * Vector3f::new(1.0, 0.0, 0.0)).norm();

        let inv_rad = 1.0 / radius;
        let unscale = Transform3::uniform_scale(inv_rad);
        radius *= config.radius;

        object_to_world = object_to_world * unscale * translation;
        let world_to_object = object_to_world.inverse();
        let area = 4.0 * PI * radius * radius;

        Sphere {
            center: object_to_world * Point3f::new(0.0, 0.0, 0.0),
            radius,
            bsdf: BsdfKey::null(),
            emitter: None,
            world_to_object,
            object_to_world,
            area,
            inv_area: 1.0 / area,
            medium: config.medium.map(|config| config.into()),
            config_id,
        }
    }
}
impl UpdateWith<SphereConfig> for Sphere {}

impl ShapeInterface for Sphere {
    fn stored_prim_num(&self) -> usize {
        1
    }

    fn effective_prim_num(&self, _scene: &Scene) -> usize {
        1
    }

    #[allow(clippy::many_single_char_names)]
    fn ray_intersect<'a, 'b>(
        &'a self,
        _idx: PrimIdx,
        ray: &'b Ray,
        scene: &'a Scene,
    ) -> Option<ItsRecord> {
        let oc = ray.origin - self.center;
        let a = ray.dir.norm_squared();
        // introducing 2h = b for optimization
        let half_b = oc.dot(&ray.dir);
        let c = oc.dot(&oc) - self.radius * self.radius;
        let delta = half_b * half_b - a * c;

        if delta > 0.0 {
            let root = delta.sqrt();

            // the possible intersection on one side of the sphere
            let mut t = (-half_b - root) / a;

            let mut pos = None;
            if t < ray.max_t && t > ray.min_t {
                // an intersection occured
                pos = Some(ray.at(t));
            } else {
                // or the other side of the sphere
                t = (-half_b + root) / a;
                if t < ray.max_t && t > ray.min_t {
                    pos = Some(ray.at(t));
                }
            }

            if let Some(pos) = pos {
                // We use x = r *sin_theta * cos_phi
                //        y = r *cos_theta
                //        z = r *sin_theta * sin_phi
                let n = (pos - self.center).normalize();
                let local_pos = self.world_to_object * (pos - self.center);

                let theta = (local_pos.y / self.radius).clamp(-1.0, 1.0).acos();
                let mut phi = local_pos.x.atan2(local_pos.z);
                if phi < 0.0 {
                    phi += 2.0 * PI;
                }
                let uv = Point2f::new(phi * INV_2PI, 1.0 - theta * INV_PI);

                // Compute partial derivatives with respect to the intersected position
                let dpdu = self.object_to_world
                    * Vector3f::new(2.0 * PI * local_pos.z, 0.0, -2.0 * PI * local_pos.x);

                let r_sin_theta = (local_pos.x * local_pos.x + local_pos.z * local_pos.z).sqrt();

                let (geo_frame, dpdv) = if r_sin_theta > 0.0 {
                    let inv_r_sin_theta = 1.0 / r_sin_theta;
                    let (sin_phi, cos_phi) =
                        (local_pos.x * inv_r_sin_theta, local_pos.z * inv_r_sin_theta);
                    let dpdv = self.object_to_world
                        * Vector3f::new(
                            -local_pos.y * sin_phi * PI,
                            theta.sin() * self.radius * PI,
                            -local_pos.y * cos_phi * PI,
                        );

                    (
                        Frame {
                            s: dpdu.normalize(),
                            t: dpdv.normalize(),
                            n,
                        },
                        dpdv,
                    )
                } else {
                    // sin(phi) = 1 , cos(phi) = 0
                    let dpdv = self.object_to_world
                        * Vector3f::new(-local_pos.y * PI, theta.sin() * self.radius * PI, 0.0);
                    (Frame::from_vector(n), dpdv)
                };

                // Both the shading and geometric frame are equivalent for spheres
                let sh_frame = geo_frame.clone();

                #[cfg(feature = "rgb")]
                {
                    Some(ItsRecord::new(
                        sh_frame.to_local(&-ray.dir),
                        t,
                        pos,
                        geo_frame,
                        sh_frame,
                        uv,
                        dpdu,
                        dpdv,
                        scene.bsdf(self.bsdf),
                        ShapeRef::Sphere(self),
                    ))
                }
                #[cfg(feature = "spectral")]
                {
                    Some(ItsRecord::new(
                        sh_frame.to_local(&-ray.dir),
                        t,
                        pos,
                        geo_frame,
                        sh_frame,
                        uv,
                        dpdu,
                        dpdv,
                        scene.bsdf(self.bsdf),
                        ShapeRef::Sphere(&self),
                        ray.wavelengths.clone(),
                    ))
                }
            } else {
                None
            }
        } else {
            None
        }
    }

    fn shadow_ray_intersect(&self, _idx: PrimIdx, ray: &ShadowRay, _scene: &Scene) -> bool {
        let oc = ray.origin - self.center;
        let a = ray.dir.norm_squared();
        // introducing 2h = b for optimization
        let half_b = oc.dot(&ray.dir);
        let c = oc.dot(&oc) - self.radius * self.radius;
        let delta = half_b * half_b - a * c;

        if delta > 0.0 {
            let root = delta.sqrt();

            // the possible intersection on one side of the sphere
            let t = (-half_b - root) / a;
            if t < ray.max_t && t > ray.min_t {
                return true;
            }

            // or the other side of the sphere
            let t = (-half_b + root) / a;
            if t < ray.max_t && t > ray.min_t {
                return true;
            }
        }
        false
    }

    fn bbox(&self, _idx: PrimIdx, _time_start: Float, _time_end: Float) -> Bbox3f {
        Bbox3f::new(
            self.center - Vector3f::new(self.radius, self.radius, self.radius),
            self.center + Vector3f::new(self.radius, self.radius, self.radius),
        )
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
        self.bsdf = bsdf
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
        self.medium.as_ref()
    }

    fn medium_mut(&mut self) -> Option<&mut Medium> {
        self.medium.as_mut()
    }

    fn config_id(&self) -> TnkiConfigId {
        self.config_id
    }

    fn sample_position(&self, sample: Vector2f) -> PositionRecord {
        let dir = warp::square_to_uniform_sphere(sample);
        PositionRecord {
            pos: self.center + dir * self.radius,
            n: dir,
            pdf: self.inv_area,
            measure: Measure::Area,
        }
    }

    fn pdf_position(&self, pos_sample: &mut PositionRecord) -> Float {
        pos_sample.pdf = self.inv_area;
        pos_sample.measure = Measure::Area;
        self.inv_area
    }

    fn sample_direct(&self, rec: &mut DirectLightRecord, sample: Vector2f) {
        let mut emit_pos_rec = self.sample_position(sample);

        // In case we sampled a point on the non visible hemisphere flip the sample for efficiency
        if emit_pos_rec.n.dot(&(rec.ref_its.pos - self.center)) < 0.0 {
            emit_pos_rec.n = -emit_pos_rec.n;
            emit_pos_rec.pos = self.center + emit_pos_rec.n * self.radius;
        }
        // Change the pdf accordingly (we only sample a hemisphere)
        emit_pos_rec.pdf *= 2.0;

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
        // This is identical to the trianglemesh pdf_direct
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

impl Debug for Sphere {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        fmt.debug_struct("Sphere")
            .field("center", &self.center)
            .field("radius", &self.radius)
            .field("area", &self.area)
            .field("inv_area", &self.inv_area)
            .field("bsdf", &self.bsdf)
            .field("bbox", &self.bbox(0, 0.0, 0.0))
            .finish()
    }
}

#[cfg(feature = "gui")]
mod gui {

    use std::collections::HashMap;

    use super::*;
    use crate::{
        base::configparsing::{ui::update_on_drag_or_lost_focus, ui::ConfigurableUi},
        emitters::{area::AreaConfig, collimated::CollimatedConfig},
        mediums::homogeneous::HomogeneousConfig,
        scene::SceneEdit,
    };

    #[derive(PartialEq)]
    enum AddEmitterType {
        None,
        Area,
        Collimated,
    }

    impl ConfigurableUi for SphereConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut should_update = false;
            let mut medium_change = None;
            let emitter = if self.emitter.is_none() {
                ""
            } else {
                " emitter"
            };
            egui::CollapsingHeader::new(format!("Sphere{}", emitter))
                .id_source(self.id)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("center");
                        update_on_drag_or_lost_focus(
                            ui.add(
                                egui::DragValue::new(&mut self.center[0])
                                    .speed(0.01)
                                    .prefix("x: "),
                            ),
                            &mut should_update,
                        );
                        update_on_drag_or_lost_focus(
                            ui.add(
                                egui::DragValue::new(&mut self.center[1])
                                    .speed(0.01)
                                    .prefix("y: "),
                            ),
                            &mut should_update,
                        );
                        update_on_drag_or_lost_focus(
                            ui.add(
                                egui::DragValue::new(&mut self.center[2])
                                    .speed(0.01)
                                    .prefix("z: "),
                            ),
                            &mut should_update,
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.label("radius");
                        update_on_drag_or_lost_focus(
                            ui.add(
                                egui::DragValue::new(&mut self.radius)
                                    .speed(0.01)
                                    .prefix(""),
                            ),
                            &mut should_update,
                        );
                    });
                    ui.add_space(4.0);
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

                    if let Some(medium) = &mut self.medium {
                        ui.group(|ui| {
                            ui.colored_label(egui::Color32::from_rgb(100, 150, 250), "\tmedium");
                            ui.add_space(-4.0);
                            ui.separator();

                            ui.horizontal(|ui| {
                                if ui
                                    .add(egui::Button::new(
                                        egui::RichText::new("🗑")
                                            .color(egui::Color32::from_rgb(200, 100, 100)),
                                    ))
                                    .on_hover_text("Remove the participating medium")
                                    .clicked()
                                {
                                    medium_change = Some(None);
                                    should_update = true;
                                }
                                if medium.configurable_ui(ui, ctx, scene_edits) {
                                    should_update = true;
                                }
                            });
                        });
                    } else {
                        if ui
                            .button("➕ ☁")
                            .on_hover_text("Add a participating medium")
                            .clicked()
                        {
                            medium_change = Some(Some(MediumConfig::Homogeneous(
                                HomogeneousConfig::default(),
                            )));
                            should_update = true;
                        }
                    }
                });

            if should_update {
                if let Some(new_medium) = medium_change {
                    self.medium = new_medium;
                }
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
