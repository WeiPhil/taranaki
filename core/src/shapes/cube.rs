use crate::{
    base::{
        bbox::Bbox3fs,
        configparsing::{Configurable, TnkiConfigId},
        ray::{Ray, ShadowRay},
        records::{DirectLightRecord, ItsRecord, PositionRecord},
        transform::{Transform3, Transform3Config},
        vector::*,
        ScalarFloat,
    },
    bsdfs::{BsdfConfig, BsdfKey, DiffuseConfig},
    emitters::{Emitter, EmitterConfig},
    gen_struct_config,
    lighthierarchy::EmitterKey,
    mediums::{Medium, MediumConfig},
    scene::Scene,
};
use std::{
    fmt::Debug,
    ops::{Deref, DerefMut},
};

use super::{PrimIdx, ShapeInterface, Triangle, TriangleMesh};

/// A cube defined to be initially in [-1,1] x [-1,1] x [-1,1]
#[derive(Clone)]
pub struct Cube(TriangleMesh);

/// A cube can be entirely seen as a TriangleMesh and we thus implement the deref operator for it
impl Deref for Cube {
    type Target = TriangleMesh;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

/// A cube can be entirely seen as a TriangleMesh and we thus implement the derefmut operator for it
impl DerefMut for Cube {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

gen_struct_config!(CubeConfig for Cube, {
    bsdf: BsdfConfig = BsdfConfig::from(DiffuseConfig::default()),
    emitter : Option<EmitterConfig> = None,
    to_world: Transform3Config = Transform3Config::default(),
    medium : Option<MediumConfig> = None,
});

#[rustfmt::skip]
static CUBE_VERTEX_POSITIONS: [[ScalarFloat; 3]; 24] = [[-1.0, 1.0, -1.0],[1.0, 1.0, 1.0],[1.0, 1.0, -1.0],[1.0, 1.0, 1.0],[-1.0, -1.0, 1.0],[1.0, -1.0, 1.0],[-1.0, 1.0, 1.0],[-1.0, -1.0, -1.0],[-1.0, -1.0, 1.0],[1.0, -1.0, -1.0],[-1.0, -1.0, 1.0],[-1.0, -1.0, -1.0],[1.0, 1.0, -1.0],[1.0, -1.0, 1.0],[1.0, -1.0, -1.0],[-1.0, 1.0, -1.0],[1.0, -1.0, -1.0],[-1.0, -1.0, -1.0],[-1.0, 1.0, 1.0],[-1.0, 1.0, 1.0],[-1.0, 1.0, -1.0],[1.0, -1.0, 1.0],[1.0, 1.0, 1.0],[1.0, 1.0, -1.0]];
#[rustfmt::skip]
static CUBE_VERTEX_NORMALS: [[ScalarFloat; 3]; 24] = [[0.0, 1.0, 0.0],[0.0, 1.0, 0.0],[0.0, 1.0, 0.0],[0.0, 0.0, 1.0],[0.0, 0.0, 1.0],[0.0, 0.0, 1.0],[-1.0, 0.0, 0.0],[-1.0, 0.0, 0.0],[-1.0, 0.0, 0.0],[0.0, -1.0, 0.0],[0.0, -1.0, 0.0],[0.0, -1.0, 0.0],[1.0, 0.0, 0.0],[1.0, 0.0, 0.0],[1.0, 0.0, 0.0],[0.0, 0.0, -1.0],[0.0, 0.0, -1.0],[0.0, 0.0, -1.0],[0.0, 1.0, 0.0],[0.0, 0.0, 1.0],[-1.0, 0.0, 0.0],[0.0, -1.0, 0.0],[1.0, 0.0, 0.0],[0.0, 0.0, -1.0]];
#[rustfmt::skip]
static CUBE_TEXT_COORDS: [[ScalarFloat; 2]; 24] = [[0.0, 1.0],[1.0, 0.0],[1.0, 1.0],[1.0, 1.0],[0.0, 0.0],[1.0, 0.0],[0.0, 1.0],[1.0, 0.0],[0.0, 0.0],[1.0, 1.0],[0.0, 0.0],[0.0, 1.0],[1.0, 1.0],[0.0, 0.0],[1.0, 0.0],[0.0, 1.0],[1.0, 0.0],[0.0, 0.0],[0.0, 0.0],[0.0, 1.0],[1.0, 1.0],[1.0, 0.0],[0.0, 1.0],[1.0, 1.0]];
#[rustfmt::skip]
static CUBE_FACES: [[usize; 3]; 12] = [[0, 1, 2],[3, 4, 5],[6, 7, 8],[9, 10, 11],[12, 13, 14],[15, 16, 17],[0, 18, 1],[3, 19, 4],[6, 20, 7],[9, 21, 10],[12, 22, 13],[15, 23, 16]];

impl From<CubeConfig> for Cube {
    fn from(config: CubeConfig) -> Cube {
        let mut vertex_positions = Vec::with_capacity(CUBE_VERTEX_POSITIONS.len());
        let mut triangles = Vec::with_capacity(CUBE_FACES.len());
        let mut vertex_normals = Vec::with_capacity(CUBE_VERTEX_POSITIONS.len());
        let mut vertex_text_coords = Vec::with_capacity(CUBE_VERTEX_POSITIONS.len());
        let config_id = config.id();
        let to_world = Transform3::from(config.to_world);

        for i in 0..CUBE_VERTEX_POSITIONS.len() {
            let vertex = Point3f::new(
                CUBE_VERTEX_POSITIONS[i][0],
                CUBE_VERTEX_POSITIONS[i][1],
                CUBE_VERTEX_POSITIONS[i][2],
            );
            let normal = Normal3f::new(
                CUBE_VERTEX_NORMALS[i][0],
                CUBE_VERTEX_NORMALS[i][1],
                CUBE_VERTEX_NORMALS[i][2],
            );
            let uv_coord = Point2f::new(CUBE_TEXT_COORDS[i][0], CUBE_TEXT_COORDS[i][1]);

            vertex_positions.push(to_world * vertex);
            // normals need to be multiplied by the inverse transposed of the original matrix
            vertex_normals.push(to_world.transform_normal(&normal));
            vertex_text_coords.push(uv_coord);
        }

        for &indexes in CUBE_FACES.iter() {
            triangles.push(Triangle { indexes })
        }

        let mesh = TriangleMesh::construct(
            vertex_positions,
            triangles,
            Some(vertex_normals),
            Some(vertex_text_coords),
            None,
            false,
            config_id,
            to_world,
            config.medium.map(|config| config.into()),
        );

        Cube(mesh)
    }
}

impl Cube {
    /// Returns the mesh's bounding box. (To access an individual triangle use the bbox(idx,...) method instead)
    pub fn mesh_bbox(&self) -> Bbox3fs {
        self.0.mesh_bbox()
    }
}

impl ShapeInterface for Cube {
    fn stored_prim_num(&self) -> usize {
        self.0.stored_prim_num()
    }

    fn effective_prim_num(&self, scene: &Scene) -> usize {
        self.0.effective_prim_num(scene)
    }

    fn ray_intersect<'a, 'b>(
        &'a self,
        idx: PrimIdx,
        ray: &'b Ray,
        scene: &'a Scene,
    ) -> Option<ItsRecord> {
        self.0.ray_intersect(idx, ray, scene)
    }

    fn shadow_ray_intersect(&self, idx: PrimIdx, ray: &ShadowRay, scene: &Scene) -> bool {
        self.0.shadow_ray_intersect(idx, ray, scene)
    }

    fn bbox(&self, idx: PrimIdx, time_start: ScalarFloat, time_end: ScalarFloat) -> Bbox3fs {
        self.0.bbox(idx, time_start, time_end)
    }

    fn is_emitter(&self) -> bool {
        self.0.is_emitter()
    }

    fn emitter_key(&self) -> Option<EmitterKey> {
        self.0.emitter_key()
    }

    fn emitter<'a, 'b>(&'a self, scene: &'b Scene) -> Option<&'b Emitter> {
        self.0.emitter(scene)
    }

    fn set_emitter(&mut self, emitter: Option<EmitterKey>) {
        self.0.set_emitter(emitter)
    }

    fn set_bsdf(&mut self, bsdf: BsdfKey) {
        self.0.set_bsdf(bsdf)
    }

    fn bsdf_key(&self) -> BsdfKey {
        self.0.bsdf_key()
    }

    fn inverse_area(&self) -> ScalarFloat {
        self.0.inverse_area()
    }

    fn area(&self) -> ScalarFloat {
        self.0.area()
    }

    fn medium(&self) -> Option<&Medium> {
        self.0.medium()
    }

    fn medium_mut(&mut self) -> Option<&mut Medium> {
        self.0.medium_mut()
    }

    fn config_id(&self) -> TnkiConfigId {
        self.0.config_id()
    }

    fn sample_position(&self, sample: Vector2f) -> PositionRecord {
        self.0.sample_position(sample)
    }

    fn pdf_position(&self, pos_sample: &mut PositionRecord) -> ScalarFloat {
        self.0.pdf_position(pos_sample)
    }

    fn sample_direct(&self, direct_light_rec: &mut DirectLightRecord, sample: Vector2f) {
        self.0.sample_direct(direct_light_rec, sample)
    }

    fn pdf_direct(&self, direct_light_rec: &DirectLightRecord) -> ScalarFloat {
        self.0.pdf_direct(direct_light_rec)
    }
}

impl Debug for Cube {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "Cube [\n{:?}\n]", self.0)
    }
}

#[cfg(feature = "gui")]
mod gui {

    use std::collections::HashMap;

    use super::*;
    use crate::{
        base::configparsing::ui::{ConfigurableUi, UpdateWith},
        emitters::{area::AreaEmitterConfig, collimated::CollimatedEmitterConfig},
        mediums::homogeneous::HomogeneousConfig,
        scene::SceneEdit,
    };

    #[derive(PartialEq)]
    enum AddEmitterType {
        None,
        Area,
        Collimated,
    }

    impl UpdateWith<CubeConfig> for Cube {}

    impl ConfigurableUi for CubeConfig {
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
            egui::CollapsingHeader::new(format!("Cube{}", emitter))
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
                                Some(EmitterConfig::AreaEmitter(AreaEmitterConfig::default()))
                            }
                            AddEmitterType::Collimated => Some(EmitterConfig::CollimatedEmitter(
                                CollimatedEmitterConfig::default(),
                            )),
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
