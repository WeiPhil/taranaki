use crate::{
    accel::*,
    base::{
        bbox::Bbox3f, configparsing::TnkiConfigId, ray::ShadowRay, records::ItsRecord,
        vector::Point3f,
    },
    base::{
        configparsing::{variants::default_accel_or_shape_vec, Configurable},
        ray::Ray,
    },
    bsdfs::{Bsdf, BsdfConfig, BsdfInterface},
    emitters::{environment::EnvironmentConfig, Emitter, EmitterConfig, EmitterInterface},
    integrators::{Integrator, IntegratorConfig},
    lighthierarchy::{EmitterKey, LightHierarchy},
    mediums::MediumInterface,
    phases::{PhaseFunctionConfig, PhaseFunctionInterface},
    samplers::{Sampler, SamplerConfig},
    sceneparser::SceneParser,
    sensors::{perspective::PerspectiveConfig, Sensor, SensorConfig},
    shapes::{Shape, ShapeConfig, ShapeInterface, InstanceConfig, Instance},
};
use serde::{Deserialize, Serialize};
use std::{fmt::Debug, path::PathBuf};

pub type SceneEdit = Box<dyn FnOnce(&mut Scene)>;

use slotmap::{new_key_type, HopSlotMap};

new_key_type! {
    pub struct BsdfKey;
}

pub type BsdfMap = HopSlotMap<BsdfKey, Bsdf>;

/**
    A datastructure containing both the geometry of the scene (with all its attached shaders)
    and a sensor type independent of the geometry involved in the scene.
**/
pub struct Scene {
    /// An indicative name for a scene
    pub name: String,

    /// The acceleration data-structure used
    accel: ShapeAccel,

    /// All the shapes present in the scene ()
    shapes: ShapeMap,

    /// All the bsdfs used in the scene
    bsdfs: BsdfMap,

    /// The sensor used in the rendering process and used to generate rays
    pub sensor: Sensor,

    /// The integrator used to render the scene
    pub integrator: Integrator,

    /// The sampler used to render the scene
    pub sampler: Sampler,

    /// A lighthierarchy
    pub lighthierarchy: LightHierarchy,

    /// Indicates wether the scene can be rendered or not (at least one shape and emitter
    /// with an acceleration data-structure for all the shapes in the scene). Note that the acceleration
    /// data-structure might need to be rebuilt because of an updated transform for example, but can still
    /// be used without getting a crash.
    /// This is usefull as one can transform shapes without necessarly having to rebuild everything for every single
    /// change. Additionally check `needs_rebuild` if this is not desired.
    valid: bool,

    /// Indicates wether the scene needs to be rebuilt because a shape or an emitter was added, updated or removed.
    needs_rebuild: bool,
}

/// Scene Configuration structure reprensenting a deserialised tnki file
#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct SceneConfig {
    pub name: String,
    pub integrator: IntegratorConfig,
    pub sensor: SensorConfig,
    pub sampler: SamplerConfig,
    #[serde(
        deserialize_with = "default_accel_or_shape_vec",
        rename(deserialize = "accel", deserialize = "shape")
    )]
    pub accel: ShapeAccelConfig,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub emitter: Vec<EmitterConfig>,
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
            emitter: Vec::new(),
            accel: ShapeAccelConfig::default(),
            sampler: SamplerConfig::default(),
            integrator: IntegratorConfig::default(),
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
    pub fn new(config: SceneConfig) -> Scene {
        let sensor = config.sensor.into();
        let integrator = config.integrator.into();
        let sampler = config.sampler.into();

        let mut bsdfs = BsdfMap::with_key();
        let mut shapes = ShapeMap::with_key();

        let mut lighthierarchy = LightHierarchy::new();

        let shape_keys = SceneParser::extract_accel(
            config.accel.clone(),
            &mut shapes,
            &mut bsdfs,
            &mut lighthierarchy,
        );

        let mut accel: ShapeAccel = config.accel.into();
        accel.set_shapes(shape_keys);

        // Parse and add all emitters (which are not associated with an acceleration data-structure
        for emitter_config in config.emitter {
            lighthierarchy.add_emitter(emitter_config.into());
        }

        let mut scene = Scene {
            name: config.name,
            accel,
            shapes,
            bsdfs,
            sensor,
            integrator,
            sampler,
            lighthierarchy,
            valid: false,
            needs_rebuild: true,
        };

        scene.init();

        scene
    }

    /// Indicates wether the scene has at least one shape and emitter and can be rendered and can be rendered
    pub fn valid(&self) -> bool {
        self.valid
    }

    /// Indicates wether the scene was invalidated through a scene edit and needs reconstruction
    pub fn needs_rebuild(&self) -> bool {
        self.needs_rebuild
    }

    pub fn ray_intersect(&self, ray: &Ray) -> Option<ItsRecord> {
        self.accel.ray_intersect(ray, &self)
    }

    pub fn shadow_ray_intersect(&self, ray: &ShadowRay) -> bool {
        self.accel.shadow_ray_intersect(ray, &self)
    }

    pub fn bbox(&self) -> &Bbox3f {
        self.accel.bbox()
    }

    pub fn bsdf(&self, bsdf_key: BsdfKey) -> &Bsdf {
        unsafe { self.bsdfs.get_unchecked(bsdf_key) }
    }

    pub fn shape(&self, shape_key: ShapeKey) -> &Shape {
        unsafe { self.shapes.get_unchecked(shape_key) }
    }

    pub fn emitter(&self, emitter_key: EmitterKey) -> &Emitter {
        self.lighthierarchy.emitter(emitter_key)
    }

    pub fn add_emitter(
        &mut self,
        emitter_config: EmitterConfig,
        shape_config_id: Option<TnkiConfigId>,
    ) {
        if let EmitterConfig::Area(_) | EmitterConfig::Collimated(_) = emitter_config {
            let shape_config_id =
                shape_config_id.expect("A shape emitter needs a corresponding shape config id!");
            for (shape_key, shape) in &mut self.shapes {
                if shape.config_id() == shape_config_id {
                    let emitter_key = SceneParser::extract_shape_emitter(
                        emitter_config,
                        shape_key,
                        &mut self.lighthierarchy,
                    );
                    shape.set_emitter(Some(emitter_key));
                    self.valid = self.valid || self.accel.valid();
                    return;
                }
            }
            error!("Failed adding a new emitter, no matching configuration id found!")
        } else {
            let emitter_key = self.lighthierarchy.add_emitter(emitter_config.into());

            // Configure if the emitter is an environment map
            let scene_bbox = self.accel.bbox();
            let scene_center = Point3f::from((scene_bbox.min.coords + scene_bbox.max.coords) * 0.5);
            match self.lighthierarchy.emitter_mut(emitter_key) {
                Emitter::Environment(env) => env.configure(&scene_bbox, scene_center),
                Emitter::Constant(env) => env.configure(&scene_bbox, scene_center),
                _ => (),
            }

            self.valid = self.valid || (!self.needs_rebuild && !self.shapes.is_empty());
        }
    }

    pub fn rebuild_scene(&mut self) {
        let nested_rebuilt = self.build_nested_aggregates();
        if !self.accel.valid() || nested_rebuilt {
            self.accel.build(&self.shapes);
        }

        let scene_bbox = self.accel.bbox();
        let scene_center = Point3f::from((scene_bbox.min.coords + scene_bbox.max.coords) * 0.5);

        self.lighthierarchy.build(scene_bbox, scene_center);

        self.needs_rebuild = false;
        self.valid = !self.shapes.is_empty() && !self.lighthierarchy.emitters().is_empty();
    }

    /// Creates the vector of shape accelerations we need to rebuild
    pub fn build_nested_aggregates(&mut self) -> bool {
        let mut nested_rebuilt = false;
        // TODO : For now this requires unsafe as the compiler doesn't know
        // that the shapes associated with acceleration data-structure are
        // mutually exclusive. There might be a better solution.
        let mut accel_aliases = Vec::new();
        for (_, shape) in &mut self.shapes {
            match shape {
                Shape::Aggregate(aggregate) => {
                    let accel_alias = aggregate.accel_mut() as *mut ShapeAccel;
                    accel_aliases.push(unsafe { &mut *accel_alias });
                }
                _ => (),
            }
        }
        // Reverse the order of build to build last added accelerations first
        for accel_alias in accel_aliases.into_iter().rev() {
            if !accel_alias.valid() {
                nested_rebuilt = true;
                accel_alias.build(&self.shapes);
            }
        }
        nested_rebuilt
    }

    /// Initializes the scene components and builds the acceleration datastructure
    pub fn init(&mut self) {
        self.rebuild_scene();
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

    /// Updates the sensor
    pub fn update_sensor(&mut self, new_config: SensorConfig) {
        match &mut self.sensor {
            Sensor::Perspective(perspective) => {
                if let SensorConfig::Perspective(config) = new_config {
                    perspective.update_with(config);
                } else {
                    error!("Incompatible sensor type");
                }
            }
            Sensor::Thinlens(thinlens) => {
                if let SensorConfig::Thinlens(config) = new_config {
                    thinlens.update_with(config);
                } else {
                    error!("Incompatible sensor type");
                }
            }
        }
    }

    /// Replaces a bsdf with the given configuration id
    pub fn replace_bsdf(&mut self, prev_config_id: TnkiConfigId, new_config: BsdfConfig) {
        for (_, bsdf) in &mut self.bsdfs {
            if prev_config_id == bsdf.config_id() {
                // TODO only update bsdf that contain bitmaps
                *bsdf = new_config.into();
                return;
            }
        }
        error!("Failed replacing bsdf, no matching configuration id found")
    }

    /// Replaces an acceleration with the given configuration id
    pub fn replace_accel(&mut self, accel_config_id: TnkiConfigId, new_config: ShapeAccelConfig) {
        for (_, shape) in &mut self.shapes {
            if let Shape::Aggregate(aggregate) = shape {
                if accel_config_id == aggregate.accel().config_id() {
                    aggregate.replace_accel(new_config.into())
                }

                self.valid = false;
                self.needs_rebuild = true;
                return;
            }
        }

        error!("Failed replacing accel, no matching configuration id found")
    }

    pub fn replace_phase(&mut self, prev_config_id: TnkiConfigId, new_config: PhaseFunctionConfig) {
        for (_, shape) in &mut self.shapes {
            if shape.medium().map_or(false, |medium| {
                medium.phase_function().config_id() == prev_config_id
            }) {
                *shape.medium_mut().unwrap().phase_function_mut() = new_config.into();
                return;
            }
        }

        // The configuration id has been found and the new configuration assigned
        error!("Failed replacing phase function, no matching configuration id found")
    }

    pub fn remove_emitter_from_shape(&mut self, shape_config_id: TnkiConfigId) {
        for (_, shape) in &mut self.shapes {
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
    /// for which `remove_emitter_from_shape` or `add_emitter_to_shape` has to be used.
    /// Triangle meshes are updated lazily and don't reload the geometry from disk.
    pub fn update_shape(
        &mut self,
        config_id: TnkiConfigId,
        new_config: ShapeConfig,
        reload_mesh: bool,
    ) {
        let mut shape_ref = None;

        let mut emitter_key_backup = None;
        let mut bsdf_key_backup = None;

        for (shape_key, shape) in self.shapes.iter_mut() {
            match shape {
                Shape::TriangleMesh(triangle_mesh) => {
                    if triangle_mesh.config_id() == config_id {
                        if let ShapeConfig::TriangleMesh(new_trimesh_config) = new_config {
                            if reload_mesh {
                                emitter_key_backup = Some(triangle_mesh.emitter_key());
                                bsdf_key_backup = Some(triangle_mesh.bsdf_key());
                                *triangle_mesh = new_trimesh_config.into();
                                self.valid = false;
                            } else {
                                triangle_mesh.update_with(new_trimesh_config);
                            }
                            shape_ref = Some((shape_key, shape));
                            break;
                        }
                    }
                }
                Shape::Aggregate(aggregate) => {
                    if aggregate.config_id() == config_id {
                        if let ShapeConfig::Aggregate(aggregate_config) = new_config {
                            aggregate.update_with(aggregate_config);
                            shape_ref = Some((shape_key, shape));
                            break;
                        }
                    }
                }
                Shape::Instance(instance) => {
                    if instance.config_id() == config_id {
                        if let ShapeConfig::Instance(mut instance_config) = new_config {
                            instance_config.shape = instance.shape();
                            bsdf_key_backup = Some(instance.bsdf_key());
                            *instance = instance_config.into();
                        }
                        shape_ref = Some((shape_key, shape));
                        break;
                    }
                }
                shape => {
                    if shape.config_id() == config_id {
                        emitter_key_backup = Some(shape.emitter_key());
                        bsdf_key_backup = Some(shape.bsdf_key());
                        *shape = new_config.into();
                        shape_ref = Some((shape_key, shape));
                        break;
                    }
                }
            }
        }

        if let Some((shape_key, shape)) = shape_ref {
            // Reset bsdf and emitters to the shape if needed
            if let Some(emitter_key) = emitter_key_backup {
                shape.set_emitter(emitter_key);
            }
            if let Some(bsdf_key) = bsdf_key_backup {
                shape.set_bsdf(bsdf_key);
            }

            // Invalidate the parent acceleration
            if self.accel.shapes().contains(&shape_key) {
                self.accel.invalidate();
            } else {
                for shape in &mut self.shapes.values_mut() {
                    if let Shape::Aggregate(aggregate) = shape {
                        if aggregate.accel().shapes().contains(&shape_key) {
                            aggregate.accel_mut().invalidate();
                        }
                    }
                }
            }

            self.needs_rebuild = true;
        } else {
            error!("Failed replacing shape, no matching configuration id found")
        }
    }

    pub fn add_instance(&mut self, inst_conf: InstanceConfig, aggregate_config_id: TnkiConfigId) {
        // Gete the aggregate shape
        let mut aggregate_key= None;
        for (shape_key,shape) in self.shapes.iter() {
            if let Shape::Aggregate(aggregate) = shape {
                if aggregate_config_id == aggregate.config_id() {
                    aggregate_key = Some(shape_key);
                    break;
                }
            }
        }
        let aggregate_key = aggregate_key.expect("No matching aggregate config!");
        
         
        // Set Shape
        let mut instance_config = inst_conf.clone();
        instance_config.shape = aggregate_key;
        let mut instance : Instance = instance_config.into();
        // Set Bsdf if any
        if let Some(bsdf_config) = inst_conf.bsdf {
             let bsdf_key = self.bsdfs.insert(bsdf_config.into());
             instance.set_bsdf(bsdf_key);
        }
        let instance_key = self.shapes.insert(Shape::Instance(instance));


        // Update the aggregate's parent acceleration
        if self.accel.shapes().contains(&aggregate_key) {
            self.accel.add_shape(instance_key); 
            return;
        } else {
            for shape in &mut self.shapes.values_mut() {
                if let Shape::Aggregate(aggregate) = shape {
                    if aggregate.accel().shapes().contains(&aggregate_key) {
                        aggregate.accel_mut().add_shape(instance_key); 
                        return;
                    }
                }
            }
        }
       
        error!("Failed adding new instance, no matching configuration id found")
    }


    /// Adds a new shape to the scene, except instances
    pub fn add_shape(&mut self, shape_config: ShapeConfig, accel_config_id: TnkiConfigId) {
        // Extract the new shape
        let (shape_to_add_key, instance_to_add_keys) =
            SceneParser::extract_shape_emitter_bsdf_and_instances(
                shape_config,
                &mut self.shapes,
                &mut self.bsdfs,
                &mut self.lighthierarchy,
            );

        // Add the shape to the right acceleration data-structure
        if self.accel.config_id() == accel_config_id {
            self.accel.add_shape(shape_to_add_key);
            for instance_to_add_key in instance_to_add_keys {
                self.accel.add_shape(instance_to_add_key);
            }
            self.valid = false;
            self.needs_rebuild = true;
            return;
        } else {
            // If not in the root accel look further in the aggregate shapes
            for shape in self.shapes.values_mut() {
                if let Shape::Aggregate(aggregate) = shape {
                    if accel_config_id == aggregate.accel().config_id() {
                        aggregate.accel_mut().add_shape(shape_to_add_key);
                        for instance_to_add_key in instance_to_add_keys {
                            aggregate.accel_mut().add_shape(instance_to_add_key);
                        }
                        self.valid = false;
                        self.needs_rebuild = true;
                        return;
                    }
                }
            }
        }

        error!("Failed adding new shape, no matching configuration id found")
    }

    pub fn remove_shape(&mut self, shape_config_id: TnkiConfigId) {
        // Deleting a shape takes a few step:
        // 1. We need to find the shape_key associated with the given shape_config_id.
        //    This is simple since we store shapes in a continous memory block
        // 2. The shape also belongs to a specific acceleration data-structure from which
        //    we need to remove it as well (i.e. from an aggregates's accel or the root accel)
        // 3. If the shape is an aggregate we also need to make sure that all the
        //    nested shapes as well as the instances are deleted accordingly.
        // 4. Finally, if any of the shapes has an associated emitter we also need to remove it

        let mut shape_to_remove_opt = None;

        for (shape_key, shape) in &mut self.shapes {
            if shape.config_id() == shape_config_id {
                shape_to_remove_opt = Some(shape_key);
                break;
            }
        }

        if let Some(shape_to_remove) = shape_to_remove_opt {
            let mut shapes_to_remove = vec![shape_to_remove];

            while let Some(shape_to_remove_key) = shapes_to_remove.pop() {
                // If the shape to remove is an aggregate add it's nested shapes to remove as well
                let shape_to_remove = &mut self.shapes[shape_to_remove_key];

                // Remove any possible emitter
                if let Some(emitter_key) = shape_to_remove.emitter_key() {
                    self.lighthierarchy.remove_emitter(emitter_key);
                }

                // If the shape is an aggregate remove its children and the instances
                if let Shape::Aggregate(aggregate) = shape_to_remove {
                    shapes_to_remove.append(&mut aggregate.accel_mut().remove_shapes());
                }

                // Delete the shape from it's parent acceleration data-structure
                // aswell as any instance of it
                if self.accel.shapes().contains(&shape_to_remove_key) {
                    self.accel.remove_shape(shape_to_remove_key);
                }
                for (shape_key, shape) in self.shapes.iter_mut() {
                    if let Shape::Aggregate(aggregate) = shape {
                        if aggregate.accel().shapes().contains(&shape_to_remove_key) {
                            aggregate.accel_mut().remove_shape(shape_to_remove_key);
                            break;
                        }
                    } else if let Shape::Instance(instance) = shape {
                        if instance.shape() == shape_to_remove_key {
                            shapes_to_remove.push(shape_key)
                        }
                    }
                }

                // We made sure the shape_key we delete has been removed from the acceleration
                // data-structure. We can now remove it from the memory aswell.
                self.shapes
                    .remove(shape_to_remove_key)
                    .expect("The associated shape doesn't exist!");
            }

            self.valid = false;
            self.needs_rebuild = true;
        } else {
            error!("Failed removing shape, no matching configuration id found")
        }
    }

    pub fn update_emitter(&mut self, config_id: TnkiConfigId, mut new_config: EmitterConfig) {
        for (emitter_key, emitter) in self.lighthierarchy.emitters() {
            if emitter.config_id() == config_id {
                // The emitter configuration does not necesarly have the associated shape key
                // Retrive it from the emitter's shape
                if let Some(shape_key) = emitter.shape_key() {
                    match &mut new_config {
                        EmitterConfig::Area(area_config) => {
                            area_config.shape = shape_key;
                        }
                        EmitterConfig::Collimated(collimated_config) => {
                            collimated_config.shape = shape_key;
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
        prev_config_id: TnkiConfigId,
        new_config: EnvironmentConfig,
        changed_filepath: bool,
    ) {
        let mut env_key = None;
        for (emitter_key, emitter) in self.lighthierarchy.emitters() {
            if emitter.config_id() == prev_config_id {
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
    use crate::base::configparsing::{ui::ConfigurableUi, TnkiConfigId};
    use crate::emitters::{ConstantEmitterConfig, EnvironmentEmitterConfig, PointEmitterConfig};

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
    enum EmitterType {
        Environment,
        Constant,
        Point,
    }

    #[derive(Debug, Clone)]
    pub struct SceneConfigUiState {
        open_panel: Panel,
        emitter_creation: Option<EmitterConfig>,
    }

    impl Default for SceneConfigUiState {
        fn default() -> Self {
            SceneConfigUiState {
                open_panel: Panel::Sampler,
                emitter_creation: None,
            }
        }
    }

    impl SceneConfig {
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
                    for emitter_config in self.emitter.iter() {
                        match emitter_config {
                            EmitterConfig::Environment(_) | EmitterConfig::Constant(_) => {
                                environment_present = true;
                                break;
                            }
                            _ => (),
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
                            .add(egui::Button::new(
                                egui::RichText::new("✔ Ok")
                                    .color(egui::Color32::from_rgb(65, 150, 60)),
                            ))
                            .clicked()
                        {
                            if let Some(new_emitter_config) =
                                self.scene_ui_state.emitter_creation.take()
                            {
                                let new_emitter_config_clone = new_emitter_config.clone();
                                self.emitter.push(new_emitter_config);
                                scene_edits.insert(
                                    new_emitter_config_clone.id(),
                                    Box::new(move |scene: &mut Scene| {
                                        scene.add_emitter(new_emitter_config_clone, None);
                                    }),
                                );
                            }
                        }
                        if ui
                            .add(egui::Button::new(
                                egui::RichText::new("✖ Cancel")
                                    .color(egui::Color32::from_rgb(200, 100, 100)),
                            ))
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
                            self.accel.configurable_ui(ui, ctx, scene_edits);
                        }
                        Panel::Emitters => {
                            // We make the reasonable assumption than only one emitter can be removed per frame
                            let mut emitter_to_delete = None;
                            for (emitter_idx, emitter_config) in
                                &mut self.emitter.iter_mut().enumerate()
                            {
                                ui.horizontal(|ui| {
                                    if ui
                                        .add(egui::Button::new(
                                            egui::RichText::new("🗑")
                                                .color(egui::Color32::from_rgb(200, 100, 100)),
                                        ))
                                        .clicked()
                                    {
                                        let emitter_id = emitter_config.id();
                                        emitter_to_delete = Some(emitter_idx);
                                        scene_edits.insert(
                                            emitter_id,
                                            Box::new(move |scene| scene.remove_emitter(emitter_id)),
                                        );
                                    }
                                    emitter_config.configurable_ui(ui, ctx, scene_edits);
                                });
                                ui.separator();
                            }
                            if let Some(emitter_idx) = emitter_to_delete {
                                self.emitter.remove(emitter_idx);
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
                    });
                });
            });

            false
        }
    }
}
