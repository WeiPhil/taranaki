use crate::{
    accel::*,
    base::{
        bbox::Bbox3f, configparsing::TnkiConfigId, ray::ShadowRay, records::ItsRecord,
        vector::Point3f,
    },
    base::{configparsing::Configurable, ray::Ray},
    bsdfs::{BsdfConfig, BsdfInterface},
    emitters::{environment::EnvironmentConfig, Emitter, EmitterConfig, EmitterInterface},
    integrators::{Integrator, IntegratorConfig},
    lighthierarchy::{EmitterKey, EmitterSlab, LightHierarchy},
    mediums::MediumInterface,
    phases::{PhaseFunctionConfig, PhaseFunctionInterface},
    samplers::independent::IndependentSamplerConfig,
    samplers::{Sampler, SamplerConfig},
    sceneparser::SceneParser,
    sensors::{perspective::PerspectiveConfig, Sensor, SensorConfig},
    shapes::{Shape, ShapeConfig, ShapeInterface},
};
use serde::{Deserialize, Serialize};
use std::{fmt::Debug, path::PathBuf};

pub type SceneEdit = Box<dyn FnOnce(&mut Scene, TnkiConfigId)>;

/**
    A datastructure containing both the geometry of the scene (with all its attached shaders)
    and a sensor type independent of the geometry involved in the scene.
**/
pub struct Scene {
    /// An indicative name for a scene
    pub name: String,

    /// The acceleration data-structure used
    accel: ShapeAccel,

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

    /// The configuration id associated to the root acceleration data-structure
    config_id: TnkiConfigId,
}

/// Scene Configuration structure reprensenting a deserialised tnki file
#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct SceneConfig {
    pub name: String,
    pub emitter: Option<Vec<EmitterConfig>>,
    pub shape: Vec<ShapeConfig>,
    pub sampler: SamplerConfig,
    pub integrator: IntegratorConfig,
    pub sensor: SensorConfig,
    #[cfg(feature = "gui")]
    #[serde(skip)]
    pub scene_ui_state: gui::SceneConfigUiState,
    #[serde(skip)]
    pub filename: PathBuf,
    #[serde(skip)]
    pub config_id: TnkiConfigId,
}

impl Configurable for SceneConfig {
    fn id(&self) -> TnkiConfigId {
        self.config_id
    }
}

impl Default for SceneConfig {
    fn default() -> Self {
        SceneConfig {
            name: String::from("Empty Scene"),
            emitter: Some(Vec::new()),
            shape: Vec::new(),
            sampler: SamplerConfig::Independent(IndependentSamplerConfig::default()),
            integrator: IntegratorConfig::default(),
            sensor: SensorConfig::Perspective(PerspectiveConfig::default()),
            filename: PathBuf::from("./empty_scene.tnki"),
            #[cfg(feature = "gui")]
            scene_ui_state: gui::SceneConfigUiState::default(),
            config_id: TnkiConfigId::gen(),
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
        let sensor = config.sensor.clone().into();
        let integrator = config.integrator.clone().into();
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

        let accel = ShapeAccel::KdTree(KdTree::new_from_shapes(shapes, shape_keys));

        let lighthierarchy = LightHierarchy::new(emitters, emitter_keys);

        let mut scene = Scene {
            name: config.name.clone(),
            sensor,
            integrator,
            sampler,
            accel,
            lighthierarchy,
            invalid_acceleration: false,
            valid: false,
            config_id: config.id(),
        };

        scene.init();

        scene
    }

    fn add_shape_in_accel(
        accel: &mut ShapeAccel,
        lighthierarchy: &mut LightHierarchy,
        mut shape_config: ShapeConfig,
        accel_parent_config_id: TnkiConfigId,
    ) -> Option<ShapeConfig> {
        // Look further down the aggregate shapes
        for (_, shape) in accel.shapes_mut() {
            match shape {
                Shape::Aggregate(aggregate) => {
                    // We are in the right parent of the acceleration data-structure, add the shape
                    if aggregate.config_id() == accel_parent_config_id {
                        let (emitters, emitter_keys) = lighthierarchy.emitters_and_keys_mut();

                        let (shapes, shape_keys) = aggregate.accel_mut().shapes_and_keys_mut();

                        SceneParser::parse_and_update_shape_config(
                            &mut shape_config,
                            shapes,
                            emitters,
                            shape_keys,
                            emitter_keys,
                        );
                        return None;
                    }

                    if let Some(config) = Scene::add_shape_in_accel(
                        aggregate.accel_mut(),
                        lighthierarchy,
                        shape_config,
                        accel_parent_config_id,
                    ) {
                        shape_config = config;
                    } else {
                        return None;
                    }
                }
                _ => (),
            }
        }

        Some(shape_config)
    }

    /// Adds a new shape to the scene
    pub fn add_shape(
        &mut self,
        mut shape_config: ShapeConfig,
        accel_parent_config_id: TnkiConfigId,
    ) {
        if accel_parent_config_id == self.config_id {
            let (emitters, emitter_keys) = self.lighthierarchy.emitters_and_keys_mut();

            let (shapes, shape_keys) = self.accel.shapes_and_keys_mut();

            SceneParser::parse_and_update_shape_config(
                &mut shape_config,
                shapes,
                emitters,
                shape_keys,
                emitter_keys,
            );

            // The configuration id has been found and the new shape added
            self.invalid_acceleration = true;
            self.valid = false;
        } else if let None = Scene::add_shape_in_accel(
            &mut self.accel,
            &mut self.lighthierarchy,
            shape_config,
            accel_parent_config_id,
        ) {
            // The configuration id has been found and the new shape added
            self.invalid_acceleration = true;
            self.valid = false;
        } else {
            error!("Failed adding new shape, no matching configuration id found")
        }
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
        let scene_bbox = self.accel.bbox();
        let scene_center = Point3f::from((scene_bbox.min.coords + scene_bbox.max.coords) * 0.5);
        match self.lighthierarchy.emitter_mut(emitter_key) {
            Emitter::Environment(env) => env.configure(&scene_bbox, scene_center),
            Emitter::Constant(env) => env.configure(&scene_bbox, scene_center),
            _ => (),
        }

        self.valid = self.valid || (!self.invalid_acceleration && !self.accel.shapes().is_empty());
    }

    pub fn rebuild_acceleration(&mut self) {
        // Rebuild any nested acceleration data-structure
        for (_, shape) in self.accel.shapes_mut() {
            match shape {
                Shape::Aggregate(aggregate) => aggregate.accel_mut().rebuild(),
                _ => (),
            }
        }
        self.accel.rebuild();

        self.invalid_acceleration = false;
        self.valid = !self.accel.shapes().is_empty() && !self.lighthierarchy.emitters().is_empty();
    }

    /// Initializes the scene components, builds the acceleration datastructure
    /// and makes sure all the cyclic dependencies are set up.
    pub fn init(&mut self) {
        // Rebuild any nested acceleration data-structure
        for (_, shape) in self.accel.shapes_mut() {
            match shape {
                Shape::Aggregate(aggregate) => aggregate.accel_mut().build(),
                _ => (),
            }
        }
        self.accel.build();

        // We provide a default bbox in case the scene is empty
        let scene_bbox = self.accel.bbox();
        let scene_center = Point3f::from((scene_bbox.min.coords + scene_bbox.max.coords) * 0.5);

        self.lighthierarchy.build(scene_bbox, scene_center);
        self.invalid_acceleration = false;
        self.valid = !self.accel.shapes().is_empty() && !self.lighthierarchy.emitters().is_empty();
    }

    pub fn replace_integrator(&mut self, new_config: IntegratorConfig) {
        self.integrator = new_config.into();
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

    fn replace_bsdf_in_accel(
        accel: &mut ShapeAccel,
        config_id: TnkiConfigId,
        mut new_config: BsdfConfig,
    ) -> Option<BsdfConfig> {
        for (_, shape) in accel.shapes_mut() {
            match shape {
                Shape::Aggregate(aggregate) => {
                    if let Some(config) =
                        Scene::replace_bsdf_in_accel(aggregate.accel_mut(), config_id, new_config)
                    {
                        new_config = config;
                    } else {
                        return None;
                    }
                }
                shape => {
                    let bsdf = shape.bsdf();
                    if bsdf.config_id() == config_id {
                        *shape.bsdf_mut() = new_config.into();
                        return None;
                    }
                }
            }
        }
        Some(new_config)
    }

    /// Replaces a bsdf with the given configuration id
    pub fn replace_bsdf(&mut self, config_id: TnkiConfigId, new_config: BsdfConfig) {
        if let None = Scene::replace_bsdf_in_accel(&mut self.accel, config_id, new_config) {
            // The configuration id has been found and the new configuration assigned
        } else {
            error!("Failed replacing bsdf, no matching configuration id found")
        }
    }

    fn replace_phase_in_accel(
        accel: &mut ShapeAccel,
        config_id: TnkiConfigId,
        mut new_config: PhaseFunctionConfig,
    ) -> Option<PhaseFunctionConfig> {
        for (_, shape) in accel.shapes_mut() {
            match shape {
                Shape::Aggregate(aggregate) => {
                    if let Some(config) =
                        Scene::replace_phase_in_accel(aggregate.accel_mut(), config_id, new_config)
                    {
                        new_config = config;
                    } else {
                        return None;
                    }
                }
                shape => {
                    if shape.medium().map_or(false, |medium| {
                        medium.phase_function().config_id() == config_id
                    }) {
                        *shape.medium_mut().unwrap().phase_function_mut() = new_config.into();
                        return None;
                    }
                }
            }
        }
        Some(new_config)
    }

    pub fn replace_phase(&mut self, config_id: TnkiConfigId, new_config: PhaseFunctionConfig) {
        if let None = Scene::replace_phase_in_accel(&mut self.accel, config_id, new_config) {
            // The configuration id has been found and the new configuration assigned
        } else {
            error!("Failed replacing phase function, no matching configuration id found")
        }
    }

    pub fn add_emitter_to_shape(
        &mut self,
        shape_config_id: TnkiConfigId,
        mut emitter_config: EmitterConfig,
    ) {
        for (shape_key, shape) in self.accel.shapes_mut() {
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
        for (_, shape) in self.accel.shapes_mut() {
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

    fn update_shape_in_accel(
        accel: &mut ShapeAccel,
        config_id: TnkiConfigId,
        mut new_config: ShapeConfig,
    ) -> Option<ShapeConfig> {
        for (_, shape) in accel.shapes_mut() {
            match shape {
                Shape::TriangleMesh(triangle_mesh) => {
                    if triangle_mesh.config_id() == config_id {
                        if let ShapeConfig::TriangleMesh(new_trimesh_config) = new_config {
                            triangle_mesh.update_from(new_trimesh_config);
                            return None;
                        } else {
                            panic!("Configuration and Shape types don't match!");
                        }
                    }
                }
                Shape::Aggregate(aggregate) => {
                    if let Some(config) =
                        Scene::update_shape_in_accel(aggregate.accel_mut(), config_id, new_config)
                    {
                        new_config = config;
                    } else {
                        return None;
                    }
                }
                shape => {
                    if shape.config_id() == config_id {
                        let emitter_key = shape.emitter_key();
                        *shape = Shape::from(new_config);
                        shape.set_emitter(emitter_key);
                        return None;
                    }
                }
            }
        }
        Some(new_config)
    }

    /// Updates a shape given a new configuration. This does not handle any associated emitter
    /// for which `remove_emitter_from_shape` or `add_emitter_to_shape` need to be used.
    /// Triangle meshes are updated lazily and don't reload the geometry from disk.
    pub fn update_shape(&mut self, config_id: TnkiConfigId, new_config: ShapeConfig) {
        if let None = Scene::update_shape_in_accel(&mut self.accel, config_id, new_config) {
            // The configuration id has been found and the new configuration assigned
            self.invalid_acceleration = true;
        } else {
            error!("Failed replacing shape, no matching configuration id found")
        }
    }

    fn remove_shape_in_accel(
        accel: &mut ShapeAccel,
        lighthierarchy: &mut LightHierarchy,
        shape_config_id: TnkiConfigId,
    ) -> bool {
        let mut shape_key = None;
        let mut remove_instances = false;
        for (key, shape) in accel.shapes_mut() {
            match shape {
                Shape::Aggregate(aggregate) => {
                    if aggregate.config_id() == shape_config_id {
                        shape_key = Some(key);
                        remove_instances = true;

                        // TODO : Remove the corresponding emitter if any
                        // if let Some(emitter_key) = shape.emitter_key() {
                        //     lighthierarchy.remove_emitter(emitter_key);
                        // }
                        break;
                    } else if Scene::remove_shape_in_accel(
                        aggregate.accel_mut(),
                        lighthierarchy,
                        shape_config_id,
                    ) {
                        return true;
                    }
                }
                shape => {
                    if shape.config_id() == shape_config_id {
                        shape_key = Some(key);
                        // Remove the corresponding emitter if any
                        if let Some(emitter_key) = shape.emitter_key() {
                            lighthierarchy.remove_emitter(emitter_key);
                        }
                        break;
                    }
                }
            }
        }
        if let Some(key) = shape_key {
            accel.remove_shape(key);

            if remove_instances {
                let (shape_slab, shape_keys) = accel.shapes_and_keys_mut();
                shape_slab.retain(|slab_key, shape| {
                    if let Shape::Instance(instance) = shape {
                        if instance.shape == key {
                            shape_keys
                                .remove(shape_keys.iter().position(|x| *x == slab_key).unwrap());
                            return false;
                        }
                    }
                    true
                });
            }
            true
        } else {
            false
        }
    }

    pub fn remove_shape(&mut self, shape_config_id: TnkiConfigId) {
        if Scene::remove_shape_in_accel(&mut self.accel, &mut self.lighthierarchy, shape_config_id)
        {
            // The configuration id has been found and the new configuration assigned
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
                            area_config.shape = self.accel.shapes().key_of(shape);
                        }
                        EmitterConfig::Collimated(collimated_config) => {
                            collimated_config.shape = self.accel.shapes().key_of(shape);
                        }
                        _ => panic!("This type of emitter is not handled for shapes"),
                    }
                }

                *self.lighthierarchy.emitter_mut(emitter_key) = new_config.into();

                let scene_bbox = self.accel.bbox();
                let scene_center =
                    Point3f::from((scene_bbox.min.coords + scene_bbox.max.coords) * 0.5);

                match self.lighthierarchy.emitter_mut(emitter_key) {
                    Emitter::Constant(env) => env.configure(&scene_bbox, scene_center),
                    Emitter::Environment(env) => env.configure(&scene_bbox, scene_center),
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
            let scene_bbox = self.accel.bbox();
            let scene_center = Point3f::from((scene_bbox.min.coords + scene_bbox.max.coords) * 0.5);

            if let Emitter::Environment(environment) = self.lighthierarchy.emitter_mut(env_key) {
                if changed_filepath {
                    *environment = new_config.into();
                } else {
                    environment.update_from(new_config);
                }
                environment.configure(&scene_bbox, scene_center);
                return;
            } else if let Emitter::Constant(environment) = self.lighthierarchy.emitter_mut(env_key)
            {
                environment.configure(&scene_bbox, scene_center);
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
        self.accel.ray_intersect(ray)
    }

    pub fn shadow_ray_intersect(&self, ray: &ShadowRay) -> bool {
        self.accel.shadow_ray_intersect(ray)
    }

    pub fn bbox(&self) -> &Bbox3f {
        self.accel.bbox()
    }

    pub fn shape(&self, shape_key: ShapeKey) -> &Shape {
        self.accel.shape(shape_key)
    }

    pub fn emitter(&self, emitter_key: EmitterKey) -> &Emitter {
        self.lighthierarchy.emitter(emitter_key)
    }

    pub fn shapes(&self) -> &ShapeSlab {
        self.accel.shapes()
    }
}

impl Debug for Scene {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Scene")
            .field("name", &self.name)
            .field("accel", &self.accel)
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
    use crate::shapes::{
        AggregateConfig, CubeConfig, RectangleConfig, SphereConfig, TriangleMeshConfig,
    };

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
        Aggregate,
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
        pub fn shape_creation_window(
            shapes: &mut Vec<ShapeConfig>,
            shape_creation: &mut Option<ShapeConfig>,
            accel_parent_config_id: TnkiConfigId,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) {
            let mut open_window = shape_creation.is_some();
            egui::Window::new("Shape Creation")
                .resizable(true)
                .vscroll(true)
                .hscroll(true)
                .open(&mut open_window)
                .show(ctx, |ui| {
                    if let Some(shape_config) = shape_creation {
                        let (mut shape_type, shape_text) = match shape_config {
                            ShapeConfig::TriangleMesh(_) => {
                                (ShapeType::TriangleMesh, "Triangle Mesh")
                            }
                            ShapeConfig::Sphere(_) => (ShapeType::Sphere, "Sphere"),
                            ShapeConfig::Cube(_) => (ShapeType::Cube, "Cube"),
                            ShapeConfig::Rectangle(_) => (ShapeType::Rectangle, "Rectangle"),
                            ShapeConfig::Aggregate(_) => (ShapeType::Aggregate, "Shape Group"),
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
                                        ui.selectable_value(
                                            &mut shape_type,
                                            ShapeType::Aggregate,
                                            "Aggregate",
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
                                ShapeType::Aggregate => {
                                    *shape_config =
                                        ShapeConfig::Aggregate(AggregateConfig::default());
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
                            if let Some(new_shape_config) = shape_creation.take() {
                                shapes.push(new_shape_config.clone());
                                scene_edits.insert(
                                    accel_parent_config_id,
                                    Box::new(
                                        move |scene: &mut Scene, accel_parent_config_id: TnkiConfigId| {
                                            scene.add_shape(new_shape_config, accel_parent_config_id);
                                        },
                                    ),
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
                            *shape_creation = None;
                        }
                    });
                });

            if !open_window {
                *shape_creation = None;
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
            SceneConfig::shape_creation_window(
                &mut self.shape,
                &mut self.scene_ui_state.shape_creation,
                self.config_id,
                ctx,
                scene_edits,
            );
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
