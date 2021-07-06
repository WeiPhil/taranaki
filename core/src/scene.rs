use crate::{
    base::ray::Ray,
    base::{
        bbox::Bbox3f, configparsing::TnkiConfigId, ray::ShadowRay, records::ItsRecord,
        vector::Point3f,
    },
    bsdfs::{BsdfConfig, BsdfPlugin},
    emitters::{environment::EnvironmentConfig, Emitter, EmitterConfig, EmitterPlugin},
    integrators::{Integrator, SamplingIntegratorConfig},
    kdtree::KdTree,
    lighthierarchy::LightHierarchy,
    samplers::{Sampler, SamplerConfig},
    sceneparser::SceneParser,
    sensors::{Sensor, SensorConfig},
    shapes::{Shape, ShapeConfig, ShapePlugin},
};
use serde::{Deserialize, Serialize};
use slab::Slab;
use std::{fmt::Debug, path::PathBuf};

pub type SceneEdit = Box<dyn FnOnce(&mut Scene, TnkiConfigId)>;

pub type ShapeSlab = Slab<Shape>;
pub type EmitterSlab = Slab<Emitter>;

pub type ShapeKey = usize;
pub type EmitterKey = usize;

/**
    A datastructure containing both the geometry of the scene (with all its attached shaders)
    and a sensor type independent of the geometry involved in the scene.
**/
pub struct Scene {
    /// An indicative name for a scene
    pub name: String,

    /// A K-Dimensional Tree (KDTree) acceleration datastructure
    kdtree: KdTree,

    /// The sensor used in the rendering process and used to generate rays
    pub sensor: Sensor,

    /// The integrator used to render the scene
    pub integrator: Integrator,

    /// The sampler used to render the scene
    pub sampler: Sampler,

    /// A lighthierarchy
    pub lighthierarchy: LightHierarchy,

    /// The scene filename on disk
    filename: PathBuf,

    /// Indicates wether the scene was invalidated through a scene edit and needs reconstruction
    invalid: bool,
}

/// Scene Configuration structure reprensenting a deserialised tnki file
#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct SceneConfig {
    pub name: String,
    pub shape: Vec<ShapeConfig>,
    pub emitter: Option<Vec<EmitterConfig>>,
    pub sampler: SamplerConfig,
    pub integrator: SamplingIntegratorConfig,
    pub sensor: SensorConfig,
    #[cfg(feature = "gui")]
    #[serde(skip)]
    pub scene_ui_state: gui::SceneConfigUiState,
}

/// Structure used to parse multiples scenes in a single file
#[derive(Deserialize, Serialize, Debug)]
pub struct MultiSceneConfig {
    pub scene: Vec<SceneConfig>,
}

impl Scene {
    /// Creates a new scene from a scene configuration and updates the scene configuration with
    /// the created references between shapes and emitters
    pub fn new(config: &mut SceneConfig, filename: PathBuf) -> Scene {
        let sensor: Sensor = config.sensor.clone().into();
        let integrator = Integrator::Sampling(config.integrator.clone().into());
        let sampler = config.sampler.clone().into();

        // Parse all shapes and associated instances
        let mut shapes = ShapeSlab::new();
        let mut emitters = EmitterSlab::new();
        let mut shape_keys = Vec::new();
        let mut emitter_keys = Vec::new();

        for shape_config in &mut config.shape {
            SceneParser::parse_and_update_shape_config(
                shape_config,
                &mut shapes,
                &mut emitters,
                &mut shape_keys,
                &mut emitter_keys,
            );
        }

        // Parse and add all emitters (which are not associated with a shape)
        if let Some(emitter_configs) = &config.emitter {
            for emitter_config in emitter_configs {
                emitter_keys.push(emitters.insert(emitter_config.clone().into()));
            }
        }

        let kdtree = KdTree::new(shapes, shape_keys);

        let lighthierarchy = LightHierarchy::new(emitters, emitter_keys);

        let mut scene = Scene {
            name: config.name.clone(),
            sensor,
            integrator,
            sampler,
            kdtree,
            lighthierarchy,
            filename,
            invalid: false,
        };

        scene.init();

        scene
    }

    pub fn rebuild_acceleration(&mut self) {
        self.kdtree.rebuild();
        self.invalid = false;
    }

    /// Initializes the scene components, builds the acceleration datastructure
    /// and makes sure all the cyclic dependencies are set up.
    pub fn init(&mut self) {
        self.kdtree.build();

        let scene_bbox = self.bbox().unwrap();
        let scene_center = Point3f::from((scene_bbox.min.coords + scene_bbox.max.coords) * 0.5);

        self.lighthierarchy.build(scene_bbox, scene_center);
    }

    pub fn replace_sampling_integrator(
        &mut self,
        new_config: SamplingIntegratorConfig,
    ) -> Result<(), &str> {
        self.integrator = Integrator::Sampling(new_config.into());
        Ok(())
    }

    pub fn replace_sampler(&mut self, new_config: SamplerConfig) -> Result<(), &str> {
        self.sampler = new_config.into();
        Ok(())
    }

    pub fn replace_sensor(&mut self, new_config: SensorConfig) -> Result<(), &str> {
        self.sensor = new_config.into();
        Ok(())
    }

    pub fn replace_bsdf(
        &mut self,
        config_id: TnkiConfigId,
        new_config: BsdfConfig,
    ) -> Result<(), &str> {
        for (shape_key, shape) in self.kdtree.shapes() {
            let bsdf = shape.bsdf();
            if bsdf.config_id() == config_id {
                *self.kdtree.shape_mut(shape_key).bsdf_mut() = new_config.into();
                return Ok(());
            }
        }
        Err("Failed replacing bsdf, no matching configuration id found")
    }

    pub fn replace_shape(
        &mut self,
        config_id: TnkiConfigId,
        new_config: ShapeConfig,
    ) -> Result<(), &str> {
        for (shape_key, shape) in self.kdtree.shapes() {
            if shape.config_id() == config_id {
                let shape_ref = self.kdtree.shape_mut(shape_key);

                // Triangles meshes are updated without reloading the original geometry from the disk
                if let Shape::TriangleMesh(triangle_mesh) = shape_ref {
                    if let ShapeConfig::TriangleMesh(new_trimesh_config) = new_config {
                        triangle_mesh.update_from(new_trimesh_config);
                    } else {
                        return Err("Configuration and Shape types don't match!");
                    }
                } else {
                    *shape_ref = new_config.into();
                }
                self.invalid = true;
                return Ok(());
            }
        }

        Err("Failed replacing shape, no matching configuration id found")
    }

    pub fn replace_emitter(
        &mut self,
        config_id: TnkiConfigId,
        new_config: EmitterConfig,
    ) -> Result<(), &str> {
        for (emitter_key, emitter) in self.lighthierarchy.emitters() {
            if emitter.config_id() == config_id {
                debug_assert!(
                    if emitter.shape(&self).is_some() {
                        if let EmitterConfig::Area(config) = &new_config {
                            config.shape
                        } else if let EmitterConfig::Collimated(config) = &new_config {
                            config.shape
                        } else {
                            0
                        }
                    } else {
                        0
                    } != std::usize::MAX,
                    "The shape reference was not set on the emitter config!"
                );

                *self.lighthierarchy.emitter_mut(emitter_key) = new_config.into();

                return Ok(());
            }
        }
        Err("Failed replacing emitter, no matching configuration id found")
    }

    pub fn replace_environment(
        &mut self,
        config_id: TnkiConfigId,
        new_config: EnvironmentConfig,
        changed_filepath: bool,
    ) -> Result<(), &str> {
        let mut env_key = None;
        for (emitter_key, emitter) in self.lighthierarchy.emitters() {
            if emitter.config_id() == config_id {
                env_key = Some(emitter_key);
            }
        }
        if let Some(env_key) = env_key {
            let scene_bbox = self.bbox().unwrap();
            let scene_center = Point3f::from((scene_bbox.min.coords + scene_bbox.max.coords) * 0.5);

            if let Emitter::Environment(environment) = self.lighthierarchy.emitter_mut(env_key) {
                if changed_filepath {
                    *environment = new_config.into();
                } else {
                    environment.update_from(new_config);
                }
                environment.configure(scene_bbox, scene_center);
                return Ok(());
            }
        }
        Err("Failed replacing environment emitter, no matching configuration id found")
    }

    pub fn invalid(&self) -> bool {
        self.invalid
    }

    pub fn set_invalid(&mut self, invalid: bool) {
        self.invalid = invalid;
    }

    pub fn ray_intersect(&self, ray: &Ray) -> Option<ItsRecord> {
        self.kdtree.ray_intersect(ray)
    }

    pub fn shadow_ray_intersect(&self, ray: &ShadowRay) -> bool {
        self.kdtree.shadow_ray_intersect(ray)
    }

    pub fn bbox(&self) -> Option<Bbox3f> {
        self.kdtree.bbox()
    }

    pub fn shape(&self, shape_key: ShapeKey) -> &Shape {
        self.kdtree.shape(shape_key)
    }

    pub fn emitter(&self, emitter_key: EmitterKey) -> &Emitter {
        self.lighthierarchy.emitter(emitter_key)
    }

    pub fn shapes(&self) -> &ShapeSlab {
        self.kdtree.shapes()
    }

    pub fn filename(&self) -> &PathBuf {
        &self.filename
    }
}

impl Debug for Scene {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Scene")
            .field("name", &self.name)
            .field("kdtree", &self.kdtree)
            .field("sensor", &self.sensor)
            .field("integrator", &self.integrator)
            .field("sampler", &self.sampler)
            .field("lighthierarchy", &self.lighthierarchy)
            .field("shapes", &String::from("(omitted)"))
            .field("emitters", &String::from("(omitted)"))
            .finish()
    }
}

/// A wrapper for all gui features in the scene
#[cfg(feature = "gui")]
mod gui {
    use super::*;
    use crate::base::configparsing::{ui::ConfigurableUi, TnkiConfigId};
    use std::collections::HashMap;

    #[derive(PartialEq, Eq, Clone, Debug)]
    enum Panel {
        Integrator,
        Sampler,
        Sensor,
        Shapes,
        Emitters,
    }
    #[derive(Debug, Clone)]
    pub struct SceneConfigUiState {
        open_panel: Panel,
    }

    impl Default for SceneConfigUiState {
        fn default() -> Self {
            SceneConfigUiState {
                open_panel: Panel::Sampler,
            }
        }
    }

    impl ConfigurableUi for SceneConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            ui.separator();
            ui.horizontal(|ui| {
                ui.selectable_value(
                    &mut self.scene_ui_state.open_panel,
                    Panel::Integrator,
                    "Integrator",
                );
                ui.selectable_value(
                    &mut self.scene_ui_state.open_panel,
                    Panel::Sampler,
                    "Sampler",
                );
                ui.selectable_value(&mut self.scene_ui_state.open_panel, Panel::Sensor, "Sensor");
                ui.selectable_value(&mut self.scene_ui_state.open_panel, Panel::Shapes, "Shapes");
                ui.selectable_value(
                    &mut self.scene_ui_state.open_panel,
                    Panel::Emitters,
                    "Emitters",
                );
            });
            ui.separator();
            egui::ScrollArea::auto_sized().show(ui, |ui| {
                ui.vertical_centered_justified(|ui| {
                    ui.group(|ui| match self.scene_ui_state.open_panel {
                        Panel::Integrator => {
                            self.integrator.configurable_ui(ui, ctx, scene_edits);
                        }
                        Panel::Sampler => {
                            self.sampler.configurable_ui(ui, ctx, scene_edits);
                        }
                        Panel::Sensor => {
                            self.sensor.configurable_ui(ui, ctx, scene_edits);
                        }
                        Panel::Shapes => {
                            let num_shapes = self.shape.len();
                            for (idx, shape_config) in &mut self.shape.iter_mut().enumerate() {
                                shape_config.configurable_ui(ui, ctx, scene_edits);
                                if idx < num_shapes - 1 {
                                    ui.separator();
                                }
                            }
                        }
                        Panel::Emitters => {
                            if let Some(emitters) = self.emitter.as_mut() {
                                let num_emitters = emitters.len();
                                for (idx, emitter_config) in &mut emitters.iter_mut().enumerate() {
                                    emitter_config.configurable_ui(ui, ctx, scene_edits);
                                    if idx < num_emitters - 1 {
                                        ui.separator();
                                    }
                                }
                            }
                        }
                    });
                });
                ui.add_space(100.0);
            });

            false
        }
    }
}
