use crate::{
    base::ray::Ray,
    base::{
        bbox::Bbox3f, configparsing::TnkiConfigId, ray::ShadowRay, records::ItsRecord,
        vector::Point3f,
    },
    bsdfs::{BsdfConfig, BsdfInterface},
    emitters::{environment::EnvironmentConfig, Emitter, EmitterConfig, EmitterInterface},
    integrators::path::PathIntegratorConfig,
    integrators::{Integrator, SamplingIntegratorConfig},
    kdtree::KdTree,
    lighthierarchy::LightHierarchy,
    mediums::MediumInterface,
    phases::{PhaseFunctionConfig, PhaseFunctionInterface},
    samplers::independent::IndependentConfig,
    samplers::{Sampler, SamplerConfig},
    sceneparser::SceneParser,
    sensors::{perspective::PerspectiveConfig, Sensor, SensorConfig},
    shapes::{Shape, ShapeConfig, ShapeInterface},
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

    /// Indicates wether the scene was invalidated through a scene edit and needs reconstruction
    invalid_acceleration: bool,

    /// Indicates wether the scene can be rendered or not (at least one shape and emitter
    /// with a built acceleration data-structure for all shapes). Note that the acceleration
    /// data-structure is not necesarly valid but should not crash as it was built at least
    /// once for all the present shapes. Additionally check `invalid_acceleration` if this is not desired.
    valid: bool,
}

/// Scene Configuration structure reprensenting a deserialised tnki file
#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct SceneConfig {
    pub name: String,
    pub emitter: Option<Vec<EmitterConfig>>,
    pub shape: Vec<ShapeConfig>,
    pub sampler: SamplerConfig,
    pub integrator: SamplingIntegratorConfig,
    pub sensor: SensorConfig,
    #[cfg(feature = "gui")]
    #[serde(skip)]
    pub scene_ui_state: gui::SceneConfigUiState,
    #[serde(skip)]
    pub filename: PathBuf,
}

impl Default for SceneConfig {
    fn default() -> Self {
        SceneConfig {
            name: String::from("Empty Scene"),
            emitter: Some(Vec::new()),
            shape: Vec::new(),
            sampler: SamplerConfig::Independent(IndependentConfig::default()),
            integrator: SamplingIntegratorConfig::Path(PathIntegratorConfig::default()),
            sensor: SensorConfig::Perspective(PerspectiveConfig::default()),
            filename: PathBuf::from("./empty_scene.tnki"),
            #[cfg(feature = "gui")]
            scene_ui_state: gui::SceneConfigUiState::default(),
        }
    }
}

/// Structure used to parse multiples scenes in a single file
#[derive(Deserialize, Serialize, Debug)]
pub struct MultiSceneConfig {
    pub scene: Vec<SceneConfig>,
}

impl Scene {
    /// Creates a new scene from a scene configuration and updates the scene configuration with
    /// the created references between shapes and emitters
    pub fn new(config: &mut SceneConfig) -> Scene {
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
        } else {
            // This allows us to add new emitters later
            config.emitter = Some(Vec::new());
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
            invalid_acceleration: false,
            valid: false,
        };

        scene.init();

        scene
    }

    pub fn add_shape(&mut self, mut shape_config: ShapeConfig) {
        let (emitters, emitter_keys) = self.lighthierarchy.emitters_and_keys_mut();
        let (shapes, shape_keys) = self.kdtree.shapes_and_keys_mut();
        SceneParser::parse_and_update_shape_config(
            &mut shape_config,
            shapes,
            emitters,
            shape_keys,
            emitter_keys,
        );
        self.invalid_acceleration = true;
        self.valid = false;
    }

    pub fn add_emitter(&mut self, emitter_config: EmitterConfig) {
        match emitter_config {
            EmitterConfig::Area(_) | EmitterConfig::Collimated(_) => {
                error!("Shape associated emitters need to be added through `add_emitter_to_shape_instead`");
                return;
            }
            _ => (),
        }
        let emitter_key = self.lighthierarchy.add_emitter(emitter_config.into());

        // Configure if the emitter is an environment map
        let scene_bbox = self.bbox().unwrap_or(Bbox3f::new(
            Point3f::new(-1.0, -1.0, -1.0),
            Point3f::new(1.0, 1.0, 1.0),
        ));
        let scene_center = Point3f::from((scene_bbox.min.coords + scene_bbox.max.coords) * 0.5);
        match self.lighthierarchy.emitter_mut(emitter_key) {
            Emitter::Environment(env) => env.configure(scene_bbox, scene_center),
            Emitter::Constant(env) => env.configure(scene_bbox, scene_center),
            _ => (),
        }

        self.valid = self.valid || (!self.invalid_acceleration && !self.kdtree.shapes().is_empty());
    }

    pub fn rebuild_acceleration(&mut self) {
        self.kdtree.rebuild();
        self.invalid_acceleration = false;
        self.valid = !self.kdtree.shapes().is_empty() && !self.lighthierarchy.emitters().is_empty();
    }

    /// Initializes the scene components, builds the acceleration datastructure
    /// and makes sure all the cyclic dependencies are set up.
    pub fn init(&mut self) {
        self.kdtree.build();

        // We provide a default bbox in case the scene is empty
        let scene_bbox = self.bbox().unwrap_or(Bbox3f::new(
            Point3f::new(-1.0, -1.0, -1.0),
            Point3f::new(1.0, 1.0, 1.0),
        ));
        let scene_center = Point3f::from((scene_bbox.min.coords + scene_bbox.max.coords) * 0.5);

        self.lighthierarchy.build(scene_bbox, scene_center);
        self.invalid_acceleration = false;
        self.valid = !self.kdtree.shapes().is_empty() && !self.lighthierarchy.emitters().is_empty();
    }

    pub fn replace_sampling_integrator(&mut self, new_config: SamplingIntegratorConfig) {
        self.integrator = Integrator::Sampling(new_config.into());
    }

    pub fn replace_sampler(&mut self, new_config: SamplerConfig) {
        self.sampler = new_config.into();
    }

    pub fn replace_sensor(&mut self, new_config: SensorConfig) {
        self.sensor = new_config.into();
    }

    pub fn update_sensor_except_film(&mut self, new_config: SensorConfig) {
        match &mut self.sensor {
            Sensor::Perspective(perspective) => {
                if let SensorConfig::Perspective(config) = new_config {
                    perspective.update_except_film_from(config);
                } else {
                    error!("Incompatible sensor type");
                }
            }
            Sensor::Thinlens(thinlens) => {
                if let SensorConfig::Thinlens(config) = new_config {
                    thinlens.update_except_film_from(config);
                } else {
                    error!("Incompatible sensor type");
                }
            }
        }
    }

    pub fn replace_bsdf(&mut self, config_id: TnkiConfigId, new_config: BsdfConfig) {
        for (shape_key, shape) in self.kdtree.shapes() {
            let bsdf = shape.bsdf();
            if bsdf.config_id() == config_id {
                *self.kdtree.shape_mut(shape_key).bsdf_mut() = new_config.into();
                return;
            }
        }
        error!("Failed replacing bsdf, no matching configuration id found")
    }

    pub fn replace_phase(&mut self, config_id: TnkiConfigId, new_config: PhaseFunctionConfig) {
        for (shape_key, shape) in self.kdtree.shapes() {
            if shape.medium().map_or(false, |medium| {
                medium.phase_function().config_id() == config_id
            }) {
                *self
                    .kdtree
                    .shape_mut(shape_key)
                    .medium_mut()
                    .unwrap()
                    .phase_function_mut() = new_config.into();
                return;
            }
        }
        error!("Failed replacing phase function, no matching configuration id found")
    }

    pub fn add_emitter_to_shape(
        &mut self,
        shape_config_id: TnkiConfigId,
        mut emitter_config: EmitterConfig,
    ) {
        for (shape_key, shape) in self.kdtree.shapes_mut() {
            if shape.config_id() == shape_config_id {
                match &mut emitter_config {
                    EmitterConfig::Area(area_config) => {
                        area_config.shape = shape_key;
                    }
                    EmitterConfig::Collimated(collimated_config) => {
                        collimated_config.shape = shape_key;
                    }
                    other => panic!("Can't add emitter of type {:?} to a shape!", other),
                }
                let new_emitter = emitter_config.into();
                let new_emitter_key = self.lighthierarchy.add_emitter(new_emitter);
                shape.set_emitter(Some(new_emitter_key));

                self.valid = self.valid || !self.invalid_acceleration;
                return;
            }
        }

        error!("Failed adding emitter to shape, no matching configuration id found")
    }

    pub fn remove_emitter_from_shape(&mut self, shape_config_id: TnkiConfigId) {
        for (_, shape) in self.kdtree.shapes_mut() {
            if shape.config_id() == shape_config_id {
                if let Some(emitter_key) = shape.emitter_key() {
                    self.lighthierarchy.remove_emitter(emitter_key);
                    shape.set_emitter(None);
                    self.valid = self.valid && !self.lighthierarchy.emitters().is_empty();
                    return;
                } else {
                    break;
                }
            }
        }

        error!("Failed removing emitter from shape, no matching configuration id found or the shape has no associated emitter")
    }

    /// Updates a shape given a new configuration. This does not handle any associated emitter
    /// for which `remove_emitter_from_shape` or `add_emitter_to_shape` need to be used.
    /// Triangle meshes are updated lazily and don't reload the geometry from disk.
    pub fn update_shape(&mut self, config_id: TnkiConfigId, new_config: ShapeConfig) {
        for (shape_key, shape) in self.kdtree.shapes() {
            if shape.config_id() == config_id {
                let shape_ref = self.kdtree.shape_mut(shape_key);

                // Triangles meshes are updated without reloading the original geometry from the disk
                if let Shape::TriangleMesh(triangle_mesh) = shape_ref {
                    if let ShapeConfig::TriangleMesh(new_trimesh_config) = new_config {
                        triangle_mesh.update_from(new_trimesh_config);
                    } else {
                        error!("Configuration and Shape types don't match!");
                        return;
                    }
                } else {
                    // If the shape has an emitter make sure to copy the key to the new emitter
                    let emitter_key = shape_ref.emitter_key();
                    *shape_ref = new_config.into();
                    shape_ref.set_emitter(emitter_key);
                }
                self.invalid_acceleration = true;
                return;
            }
        }

        error!("Failed replacing shape, no matching configuration id found")
    }

    pub fn remove_shape(&mut self, config_id: TnkiConfigId) {
        let mut shape_key = None;
        for (key, shape) in self.kdtree.shapes() {
            if shape.config_id() == config_id {
                shape_key = Some(key);
                let shape_ref = self.kdtree.shape(key);
                // Remove the corresponding emitter if any
                if let Some(emitter_key) = shape_ref.emitter_key() {
                    self.lighthierarchy.remove_emitter(emitter_key);
                }
                break;
            }
        }
        if let Some(key) = shape_key {
            self.kdtree.remove_shape(key);
            self.invalid_acceleration = true;
            self.valid = false;
        } else {
            error!("Failed removing shape, no matching configuration id found")
        }
    }

    pub fn update_emitter(&mut self, config_id: TnkiConfigId, mut new_config: EmitterConfig) {
        for (emitter_key, emitter) in self.lighthierarchy.emitters() {
            if emitter.config_id() == config_id {
                // The emitter configuration does not necesarly have the associated shape key
                // Retrive it from the emitter's shape
                if let Some(shape) = emitter.shape(&self) {
                    match &mut new_config {
                        EmitterConfig::Area(area_config) => {
                            area_config.shape = self.kdtree.shapes().key_of(shape);
                        }
                        EmitterConfig::Collimated(collimated_config) => {
                            collimated_config.shape = self.kdtree.shapes().key_of(shape);
                        }
                        _ => panic!("This type of emitter is not handled for shapes"),
                    }
                }

                *self.lighthierarchy.emitter_mut(emitter_key) = new_config.into();

                let scene_bbox = self.bbox().unwrap_or(Bbox3f::new(
                    Point3f::new(-1.0, -1.0, -1.0),
                    Point3f::new(1.0, 1.0, 1.0),
                ));
                let scene_center =
                    Point3f::from((scene_bbox.min.coords + scene_bbox.max.coords) * 0.5);

                match self.lighthierarchy.emitter_mut(emitter_key) {
                    Emitter::Constant(env) => env.configure(scene_bbox, scene_center),
                    Emitter::Environment(env) => env.configure(scene_bbox, scene_center),
                    _ => (),
                }

                return;
            }
        }
        error!("Failed replacing emitter, no matching configuration id found")
    }

    pub fn remove_emitter(&mut self, config_id: TnkiConfigId) {
        let mut emitter_key = None;
        for (key, emitter) in self.lighthierarchy.emitters() {
            if emitter.config_id() == config_id {
                emitter_key = Some(key);
                break;
            }
        }
        if let Some(key) = emitter_key {
            self.lighthierarchy.remove_emitter(key);
        } else {
            error!("Failed removing emitter, no matching configuration id found")
        }
        self.valid = self.valid && !self.lighthierarchy.emitters().is_empty();
    }

    /// Faster replace variant for environment maps that avoids reloading the bitmap if not changed
    pub fn replace_environment(
        &mut self,
        config_id: TnkiConfigId,
        new_config: EnvironmentConfig,
        changed_filepath: bool,
    ) {
        let mut env_key = None;
        for (emitter_key, emitter) in self.lighthierarchy.emitters() {
            if emitter.config_id() == config_id {
                env_key = Some(emitter_key);
            }
        }
        if let Some(env_key) = env_key {
            // We provide a default bbox in case the scene is empty
            let scene_bbox = self.bbox().unwrap_or(Bbox3f::new(
                Point3f::new(-1.0, -1.0, -1.0),
                Point3f::new(1.0, 1.0, 1.0),
            ));
            let scene_center = Point3f::from((scene_bbox.min.coords + scene_bbox.max.coords) * 0.5);

            if let Emitter::Environment(environment) = self.lighthierarchy.emitter_mut(env_key) {
                if changed_filepath {
                    *environment = new_config.into();
                } else {
                    environment.update_from(new_config);
                }
                environment.configure(scene_bbox, scene_center);
                return;
            } else if let Emitter::Constant(environment) = self.lighthierarchy.emitter_mut(env_key)
            {
                environment.configure(scene_bbox, scene_center);
                return;
            }
        }
        error!("Failed replacing environment emitter, no matching configuration id found");
    }

    pub fn valid(&self) -> bool {
        self.valid
    }

    pub fn invalid_acceleration(&self) -> bool {
        self.invalid_acceleration
    }

    pub fn ray_intersect(&self, ray: &Ray) -> Option<ItsRecord> {
        self.kdtree.ray_intersect(ray)
        // self.kdtree.debug_ray_intersect(ray)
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
    use crate::base::configparsing::{ui::ConfigurableUi, Configurable, TnkiConfigId};
    use crate::emitters::{ConstantEmitterConfig, EnvironmentEmitterConfig, PointEmitterConfig};
    use crate::shapes::{CubeConfig, RectangleConfig, SphereConfig, TriangleMeshConfig};

    use std::collections::HashMap;

    #[derive(PartialEq, Eq, Clone, Debug)]
    enum Panel {
        Integrator,
        Sampler,
        Sensor,
        Shapes,
        Emitters,
    }

    #[derive(PartialEq, Eq, Debug, Clone)]
    enum ShapeType {
        TriangleMesh,
        Rectangle,
        Cube,
        Sphere,
    }

    #[derive(PartialEq, Eq, Debug, Clone)]
    enum EmitterType {
        Environment,
        Constant,
        Point,
    }

    #[derive(Debug, Clone)]
    pub struct SceneConfigUiState {
        open_panel: Panel,
        shape_creation: Option<ShapeConfig>,
        emitter_creation: Option<EmitterConfig>,
    }

    impl Default for SceneConfigUiState {
        fn default() -> Self {
            SceneConfigUiState {
                open_panel: Panel::Sampler,
                shape_creation: None,
                emitter_creation: None,
            }
        }
    }

    impl SceneConfig {
        fn shape_creation_window(
            &mut self,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) {
            let mut open_window = self.scene_ui_state.shape_creation.is_some();
            egui::Window::new("Shape Creation")
                .resizable(true)
                .vscroll(true)
                .hscroll(true)
                .open(&mut open_window)
                .show(ctx, |ui| {
                    if let Some(shape_config) = self.scene_ui_state.shape_creation.as_mut() {
                        let (mut shape_type, shape_text) = match shape_config {
                            ShapeConfig::TriangleMesh(_) => {
                                (ShapeType::TriangleMesh, "Triangle Mesh")
                            }
                            ShapeConfig::Sphere(_) => (ShapeType::Sphere, "Sphere"),
                            ShapeConfig::Cube(_) => (ShapeType::Cube, "Cube"),
                            ShapeConfig::Rectangle(_) => (ShapeType::Rectangle, "Rectangle"),
                        };
                        let current_shape_type = shape_type.clone();
                        ui.vertical_centered_justified(|ui| {
                            ui.horizontal(|ui| {
                                ui.label("Shape type: ");
                                egui::ComboBox::from_id_source("change_shape_combobox")
                                    .selected_text(shape_text)
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(
                                            &mut shape_type,
                                            ShapeType::TriangleMesh,
                                            "Triangle Mesh",
                                        );
                                        ui.selectable_value(
                                            &mut shape_type,
                                            ShapeType::Rectangle,
                                            "Rectangle",
                                        );
                                        ui.selectable_value(
                                            &mut shape_type,
                                            ShapeType::Cube,
                                            "Cube",
                                        );
                                        ui.selectable_value(
                                            &mut shape_type,
                                            ShapeType::Sphere,
                                            "Sphere",
                                        );
                                    });
                            })
                        });
                        if current_shape_type != shape_type {
                            match shape_type {
                                ShapeType::TriangleMesh => {
                                    *shape_config =
                                        ShapeConfig::TriangleMesh(TriangleMeshConfig::default());
                                }
                                ShapeType::Rectangle => {
                                    *shape_config =
                                        ShapeConfig::Rectangle(RectangleConfig::default());
                                }
                                ShapeType::Cube => {
                                    *shape_config = ShapeConfig::Cube(CubeConfig::default());
                                }
                                ShapeType::Sphere => {
                                    *shape_config = ShapeConfig::Sphere(SphereConfig::default());
                                }
                            }
                        }
                        let mut dummy_scene_edits = HashMap::new();
                        shape_config.configurable_ui(ui, ctx, &mut dummy_scene_edits);
                    }
                    ui.separator();

                    ui.vertical_centered_justified(|ui| {
                        if ui
                            .add(
                                egui::Button::new("✔ Ok")
                                    .text_color(egui::Color32::from_rgb(65, 150, 60)),
                            )
                            .clicked()
                        {
                            if let Some(new_shape_config) =
                                self.scene_ui_state.shape_creation.take()
                            {
                                self.shape.push(new_shape_config.clone());
                                scene_edits.insert(
                                    TnkiConfigId::invalid(),
                                    Box::new(move |scene: &mut Scene, _id: TnkiConfigId| {
                                        scene.add_shape(new_shape_config);
                                    }),
                                );
                            }
                        }
                        if ui
                            .add(
                                egui::Button::new("✖ Cancel")
                                    .text_color(egui::Color32::from_rgb(200, 100, 100)),
                            )
                            .clicked()
                        {
                            self.scene_ui_state.shape_creation = None;
                        }
                    });
                });

            if !open_window {
                self.scene_ui_state.shape_creation = None;
            }
        }

        fn emitter_creation_window(
            &mut self,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) {
            let mut open_window = self.scene_ui_state.emitter_creation.is_some();
            egui::Window::new("Emitter Creation")
                .resizable(true)
                .vscroll(true)
                .open(&mut open_window)
                .show(ctx, |ui| {
                    // Check if an environment map is already present
                    let mut environment_present = false;
                    if let Some(emitters) = self.emitter.as_ref() {
                        for emitter_config in emitters.iter() {
                            match emitter_config {
                                EmitterConfig::Environment(_) | EmitterConfig::Constant(_) => {
                                    environment_present = true;
                                    break;
                                }
                                _ => (),
                            }
                        }
                    }

                    let mut created_emitter_is_env = false;
                    if let Some(emitter_config) = self.scene_ui_state.emitter_creation.as_mut() {
                        let (mut emitter_type, emitter_text) = match emitter_config {
                            EmitterConfig::Environment(_) => {
                                created_emitter_is_env = true;
                                (EmitterType::Environment, "Environment Emitter")
                            }
                            EmitterConfig::Constant(_) => {
                                created_emitter_is_env = true;
                                (EmitterType::Constant, "Constant Emitter")
                            }
                            EmitterConfig::Point(_) => (EmitterType::Point, "Point Light"),
                            _ => panic!("Can't create emitters that need a shape"),
                        };
                        let current_emitter_type = emitter_type.clone();
                        ui.vertical_centered_justified(|ui| {
                            ui.horizontal(|ui| {
                                ui.label("Emitter type: ");
                                egui::ComboBox::from_id_source("change_emitter_combobox")
                                    .selected_text(emitter_text)
                                    .width(140.0)
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(
                                            &mut emitter_type,
                                            EmitterType::Environment,
                                            "Environment Emitter",
                                        );
                                        ui.selectable_value(
                                            &mut emitter_type,
                                            EmitterType::Constant,
                                            "Constant Emitter",
                                        );
                                        ui.selectable_value(
                                            &mut emitter_type,
                                            EmitterType::Point,
                                            "Point Light",
                                        );
                                    });
                            })
                        });
                        if current_emitter_type != emitter_type {
                            match emitter_type {
                                EmitterType::Environment => {
                                    *emitter_config = EmitterConfig::Environment(
                                        EnvironmentEmitterConfig::default(),
                                    );
                                }
                                EmitterType::Constant => {
                                    *emitter_config =
                                        EmitterConfig::Constant(ConstantEmitterConfig::default());
                                }
                                EmitterType::Point => {
                                    *emitter_config =
                                        EmitterConfig::Point(PointEmitterConfig::default());
                                }
                            }
                        }
                        let mut dummy_scene_edits = HashMap::new();
                        emitter_config.configurable_ui(ui, ctx, &mut dummy_scene_edits);
                    }
                    ui.separator();

                    ui.vertical_centered_justified(|ui| {
                        let can_add_emitter = !environment_present || !created_emitter_is_env;
                        ui.set_enabled(can_add_emitter);
                        if !can_add_emitter {
                            ui.colored_label(
                                egui::Color32::from_rgb(200, 100, 100),
                                "Only one environment emitter can be used in the scene",
                            );
                        }
                        if ui
                            .add(
                                egui::Button::new("✔ Ok")
                                    .text_color(egui::Color32::from_rgb(65, 150, 60)),
                            )
                            .clicked()
                        {
                            if let Some(new_emitter_config) =
                                self.scene_ui_state.emitter_creation.take()
                            {
                                if let Some(emitters) = self.emitter.as_mut() {
                                    emitters.push(new_emitter_config.clone());
                                    scene_edits.insert(
                                        TnkiConfigId::invalid(),
                                        Box::new(move |scene: &mut Scene, _id: TnkiConfigId| {
                                            scene.add_emitter(new_emitter_config);
                                        }),
                                    );
                                }
                            }
                        }
                        if ui
                            .add(
                                egui::Button::new("✖ Cancel")
                                    .text_color(egui::Color32::from_rgb(200, 100, 100)),
                            )
                            .clicked()
                        {
                            self.scene_ui_state.emitter_creation = None;
                        }
                    });
                });

            if !open_window {
                self.scene_ui_state.emitter_creation = None;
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
            self.shape_creation_window(ctx, scene_edits);
            self.emitter_creation_window(ctx, scene_edits);

            ui.separator();
            ui.horizontal(|ui| {
                ui.selectable_value(
                    &mut self.scene_ui_state.open_panel,
                    Panel::Integrator,
                    "∫ Integrator",
                );
                ui.selectable_value(
                    &mut self.scene_ui_state.open_panel,
                    Panel::Sampler,
                    "🎲 Sampler",
                );
                ui.selectable_value(
                    &mut self.scene_ui_state.open_panel,
                    Panel::Sensor,
                    "📷 Sensor",
                );
                ui.selectable_value(
                    &mut self.scene_ui_state.open_panel,
                    Panel::Shapes,
                    "⬟ Shapes",
                );
                ui.selectable_value(
                    &mut self.scene_ui_state.open_panel,
                    Panel::Emitters,
                    "💡 Emitters",
                );
            });
            ui.separator();
            egui::ScrollArea::vertical().show(ui, |ui| {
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
                            // We make the reasonable assumption than only one shape can be removed per frame
                            let mut shape_to_delete = None;
                            for (shape_idx, shape_config) in &mut self.shape.iter_mut().enumerate()
                            {
                                ui.horizontal(|ui| {
                                    if ui
                                        .add(
                                            egui::Button::new("🗑")
                                                .text_color(egui::Color32::from_rgb(200, 100, 100)),
                                        )
                                        .clicked()
                                    {
                                        let shape_id = shape_config.id();
                                        scene_edits.insert(
                                            shape_id,
                                            Box::new(|scene, config_id| {
                                                scene.remove_shape(config_id)
                                            }),
                                        );
                                        shape_to_delete = Some(shape_idx);
                                    }
                                    shape_config.configurable_ui(ui, ctx, scene_edits);
                                });
                                ui.separator();
                            }
                            if let Some(shape_idx) = shape_to_delete {
                                self.shape.remove(shape_idx);
                            }
                            if ui.button("➕ ⬟").on_hover_text("Add a new Shape").clicked()
                                && self.scene_ui_state.shape_creation.is_none()
                            {
                                self.scene_ui_state.shape_creation =
                                    Some(ShapeConfig::Sphere(SphereConfig::default()));
                            }
                        }
                        Panel::Emitters => {
                            if let Some(emitters) = self.emitter.as_mut() {
                                // We make the reasonable assumption than only one emitter can be removed per frame
                                let mut emitter_to_delete = None;
                                for (emitter_idx, emitter_config) in
                                    &mut emitters.iter_mut().enumerate()
                                {
                                    ui.horizontal(|ui| {
                                        if ui
                                            .add(
                                                egui::Button::new("🗑").text_color(
                                                    egui::Color32::from_rgb(200, 100, 100),
                                                ),
                                            )
                                            .clicked()
                                        {
                                            let emitter_id = emitter_config.id();
                                            scene_edits.insert(
                                                emitter_id,
                                                Box::new(|scene, config_id| {
                                                    scene.remove_emitter(config_id)
                                                }),
                                            );
                                            emitter_to_delete = Some(emitter_idx);
                                        }
                                        emitter_config.configurable_ui(ui, ctx, scene_edits);
                                    });
                                    ui.separator();
                                }
                                if let Some(emitter_idx) = emitter_to_delete {
                                    emitters.remove(emitter_idx);
                                }
                                if ui
                                    .button("➕ 💡")
                                    .on_hover_text("Add a new Emitter")
                                    .clicked()
                                    && self.scene_ui_state.emitter_creation.is_none()
                                {
                                    self.scene_ui_state.emitter_creation =
                                        Some(EmitterConfig::Point(PointEmitterConfig::default()));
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
