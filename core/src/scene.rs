use crate::{
    base::ray::Ray,
    base::{
        bbox::Bbox3f, configparsing::TnkiConfigId, ray::ShadowRay, records::ItsRecord,
        vector::Point3f,
    },
    bsdfs::{BsdfConfig, BsdfPlugin},
    emitters::{Emitter, EmitterConfig},
    integrators::{Integrator, SamplingIntegratorConfig},
    kdtree::KdTree,
    lighthierarchy::LightHierarchy,
    samplers::{Sampler, SamplerConfig, SamplerPlugin},
    sceneparser::SceneParser,
    sensors::{Sensor, SensorConfig},
    shapes::{Shape, ShapeConfig, ShapePlugin},
};
use serde::{Deserialize, Serialize};
use slab::Slab;
use std::{fmt::Debug, path::PathBuf};

#[cfg(feature = "gui")]
use crate::base::configparsing::ConfigUi;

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

    /// The scene configuration that generated the scene
    /// When editing a scene this is temporarly taken to allow a safe mutable access to self
    config: Option<SceneConfig>,

    /// The scene filename on disk
    filename: PathBuf,

    /// Indicates wether the scene has changed since it was last rendered
    changed: bool,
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
}

/// Structure used to parse multiples scenes in a single file
#[derive(Deserialize, Serialize, Debug)]
pub struct MultiSceneConfig {
    pub scene: Vec<SceneConfig>,
}

impl Scene {
    /// Creates a new scene from a scene configuration
    pub fn new(config: SceneConfig, filename: PathBuf) -> Scene {
        let initial_config = config.clone();
        let sensor: Sensor = config.sensor.into();
        let integrator = Integrator::Sampling(config.integrator.into());
        let sampler = config.sampler.into();

        // Parse all shapes and associated instances
        let mut shapes = ShapeSlab::new();
        let mut emitters = EmitterSlab::new();
        let mut shape_keys = Vec::new();
        let mut emitter_keys = Vec::new();

        for shape_config in config.shape {
            SceneParser::parse_shape_config(
                shape_config,
                &mut shapes,
                &mut emitters,
                &mut shape_keys,
                &mut emitter_keys,
            );
        }

        // Parse and add all emitters (which are not associated with a shape)
        if let Some(emitter_configs) = config.emitter {
            for emitter_config in emitter_configs {
                emitter_keys.push(emitters.insert(emitter_config.into()));
            }
        }

        let kdtree = KdTree::new(shapes, shape_keys);

        let lighthierarchy = LightHierarchy::new(emitters, emitter_keys);

        let mut scene = Scene {
            name: config.name,
            sensor,
            integrator,
            sampler,
            kdtree,
            lighthierarchy,
            filename,
            config: Some(initial_config),
            changed: false,
        };

        scene.init();

        scene
    }

    pub fn rebuild(&mut self) {
        if let Some(config) = self.config.clone() {
            // Save the current working directory
            let current_working_dir = std::env::current_dir().unwrap();

            // Set the working directory to the scene filename
            std::env::set_current_dir(
                self.filename
                    .parent()
                    .expect("Scene filepath has no parent directory!"),
            )
            .expect("Could not set new working directory");

            self.sensor = config.sensor.into();
            self.integrator = Integrator::Sampling(config.integrator.into());
            self.sampler = config.sampler.into();

            // Parse all shapes and associated instances
            let mut shapes = ShapeSlab::new();
            let mut emitters = EmitterSlab::new();
            let mut shape_keys = Vec::new();
            let mut emitter_keys = Vec::new();

            for shape_config in config.shape {
                SceneParser::parse_shape_config(
                    shape_config,
                    &mut shapes,
                    &mut emitters,
                    &mut shape_keys,
                    &mut emitter_keys,
                );
            }

            // Parse and add all emitters (which are not associated with a shape)
            if let Some(emitter_configs) = config.emitter {
                for emitter_config in emitter_configs {
                    emitter_keys.push(emitters.insert(emitter_config.into()));
                }
            }

            self.kdtree = KdTree::new(shapes, shape_keys);

            self.lighthierarchy = LightHierarchy::new(emitters, emitter_keys);

            self.init();

            std::env::set_current_dir(current_working_dir)
                .expect("Could not set saved working directory");
        }
    }

    /// Initializes the scene components, builds the acceleration datastructure
    /// and makes sure all the cyclic dependencies are set up.
    pub fn init(&mut self) {
        self.kdtree.build();

        let scene_bbox = self.bbox().unwrap();
        let scene_center = Point3f::from((scene_bbox.min.coords + scene_bbox.max.coords) * 0.5);

        self.lighthierarchy.build(scene_bbox, scene_center);
    }

    pub fn config(&self) -> Option<&SceneConfig> {
        self.config.as_ref()
    }

    pub fn config_mut(&mut self) -> Option<&mut SceneConfig> {
        self.config.as_mut()
    }

    pub fn set_samples_per_progression(&mut self, samples_per_progression: usize) {
        self.config
            .as_mut()
            .map(|config| match &mut config.sampler {
                SamplerConfig::Independent(config) => {
                    config.samples_per_progression = samples_per_progression
                }
            });

        self.sampler
            .set_samples_per_progression(samples_per_progression)
    }

    pub fn replace_bsdf(
        &mut self,
        config_id: TnkiConfigId,
        new_config: BsdfConfig,
    ) -> Result<(), &str> {
        for (shape_key, shape) in self.kdtree.shapes() {
            let bsdf = shape.bsdf();
            // println!("bsdf {:?}", bsdf);
            if bsdf.config_id() == config_id {
                // println!("new_config : {:?}", new_config.id());
                *self.kdtree.shape_mut(shape_key).bsdf_mut() = new_config.into();
                // println!("replacing!");
                // println!(
                //     "after : {:?}",
                //     self.kdtree.shape_mut(shape_key).bsdf().config_id()
                // );
                self.changed = true;
                return Ok(());
            }
        }
        Err("Failed replacing bsdf")
    }

    pub fn changed(&self) -> bool {
        self.changed
    }

    pub fn set_changed(&mut self, changed: bool) {
        self.changed = changed;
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

#[cfg(feature = "gui")]
impl Scene {
    pub fn update(&mut self, ui: &mut egui::Ui, ctx: &egui::CtxRef) {
        if ui.button("Brute-Force Rebuild!").clicked() {
            self.rebuild();
        }

        if let Some(mut config) = self.config.take() {
            config.configurable_ui(ui, ctx, self);
            self.config = Some(config);
        }
    }
}

#[cfg(feature = "gui")]
impl ConfigUi for SceneConfig {
    fn configurable_ui(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::CtxRef,
        scene: &mut Scene,
    ) -> bool {
        egui::CollapsingHeader::new("Integrator").show(ui, |ui| {
            ui.label(format!("{:?}", &self.integrator));
        });

        egui::CollapsingHeader::new("Shapes").show(ui, |ui| {
            for shape_config in &mut self.shape {
                ui.group(|ui| shape_config.configurable_ui(ui, ctx, scene));
            }
        });

        egui::CollapsingHeader::new("Emitters").show(ui, |ui| {
            if let Some(emitters) = &self.emitter {
                for emitter_config in emitters {
                    ui.label(format!("{:?}", emitter_config));
                }
            }
        });
        false
    }
}
