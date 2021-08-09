pub mod cube;
pub mod instance;
pub mod rectangle;
pub mod sphere;
pub mod trianglemesh;

pub use self::{cube::*, instance::Instance, rectangle::*, sphere::*, trianglemesh::*};

use crate::{
    base::bbox::Bbox3f,
    base::ray::{Ray, ShadowRay},
    base::{
        configparsing::Configurable,
        records::{DirectLightRecord, ItsRecord, PositionRecord},
    },
    base::{configparsing::TnkiConfigId, vector::Vector2f, Float},
    bsdfs::Bsdf,
    emitters::Emitter,
    gen_enum_config,
    mediums::Medium,
    scene::{EmitterKey, Scene},
};

/// Primitive index inside a shape (non-unique)
pub type PrimIdx = usize;

/// A generic shape enum to store concrete types that implement the ShapeInterface trait
#[enum_dispatch(ShapeInterface)]
#[derive(Debug, Clone)]
pub enum Shape {
    TriangleMesh(TriangleMesh),
    Sphere(Sphere),
    Rectangle(Rectangle),
    Cube(Cube),
    Instance(Instance),
}

gen_enum_config!(ShapeConfig for Shape, {
    TriangleMesh as "obj" : TriangleMeshConfig,
    Rectangle as "rectangle" : RectangleConfig,
    Cube as "cube" : CubeConfig,
    Sphere as "sphere" : SphereConfig,
});

/// A reference wrapper to a generic shape
#[derive(Debug, Clone, Copy)]
pub enum ShapeRef<'shape> {
    TriangleMesh(&'shape TriangleMesh),
    Sphere(&'shape Sphere),
    Rectangle(&'shape Rectangle),
    Cube(&'shape Cube),
    Instance(&'shape Instance),
}

/// A trait that any shape should implement
#[enum_dispatch]
pub trait ShapeInterface {
    /// Returns the underlying idxs ids
    fn get_num_primitives(&self) -> usize;

    /// TEMPORARY BRUTEFORCE METHOD FOR SHAPE INTERSECTION IN VOLUMES
    fn debug_ray_intersect(&self, ray: &Ray) -> Option<ItsRecord>;

    /// A ray intersection with the hittable returning a complete record
    fn ray_intersect(
        &self,
        idx: PrimIdx, //> non-unique index inside the shape (triangle index for example)
        ray: &Ray,
    ) -> Option<ItsRecord>;

    /// A shadow ray intersection returning just if there was any intersection
    /// without further information about where and on what
    fn shadow_ray_intersect(&self, idx: PrimIdx, ray: &ShadowRay) -> bool;

    /// Returns the enclosing bbox of the hittable between time_start and time_end
    fn bbox(&self, idx: PrimIdx, time_start: Float, time_end: Float) -> Option<Bbox3f>;

    /// Is this an emitter ?
    fn is_emitter(&self) -> bool;

    /// The emitter reference key if any
    fn emitter_key(&self) -> Option<EmitterKey>;

    /// Returns a reference to the associated emitter or None if none are associated
    fn emitter<'a, 'b>(&'a self, scene: &'b Scene) -> Option<&'b Emitter>;

    /// Sets the associated emitter for this shape
    fn set_emitter(&mut self, emitter: Option<EmitterKey>);

    /// Returns the inverse of the total surface area of the shape
    fn inverse_area(&self) -> Float;

    /// Returns the total surface area of the shape
    fn area(&self) -> Float;

    /// Returns a reference to the bsdf
    fn bsdf(&self) -> &Bsdf;

    /// Returns a mutable reference to the bsdf
    fn bsdf_mut(&mut self) -> &mut Bsdf;

    /// Returns a reference to the underlying medium
    fn medium(&self) -> Option<&Medium>;

    /// Returns a mutable reference to the underlying medium
    fn medium_mut(&mut self) -> Option<&mut Medium>;

    /// Returns the unique id of the configuration used to create this shape
    fn config_id(&self) -> TnkiConfigId;

    /**** Sampling logic *****/

    /** Uniformly samples a position on the shape and returns the sampled position,
     *  the associated shading normal and the probability of sampling that position.
     */
    fn sample_position(&self, sample: Vector2f) -> PositionRecord;

    /// Returns the probability of sampling the position given by the PositionRecord, fills it and returns the pdf
    fn pdf_position(&self, pos_sample: &mut PositionRecord) -> Float;

    /// Samples the direct illumination for emitter shapes
    fn sample_direct(&self, direct_light_rec: &mut DirectLightRecord, sample: Vector2f);

    /// Returns the probability of sampling the direct illumination on emitter shapes
    fn pdf_direct(&self, direct_light_rec: &DirectLightRecord) -> Float;
}

/** Shape **/

/// Manual dispatching of ShapeRefs to avoid the reimplementation of all the reference variants of the shapes
impl ShapeInterface for ShapeRef<'_> {
    fn get_num_primitives(&self) -> usize {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.get_num_primitives(),
            ShapeRef::Sphere(shape) => shape.get_num_primitives(),
            ShapeRef::Rectangle(shape) => shape.get_num_primitives(),
            ShapeRef::Cube(shape) => shape.get_num_primitives(),
            ShapeRef::Instance(shape) => shape.get_num_primitives(),
        }
    }

    /// TEMPORARY BRUTEFORCE METHOD FOR SHAPE INTERSECTION IN VOLUMES
    fn debug_ray_intersect(&self, ray: &Ray) -> Option<ItsRecord> {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.debug_ray_intersect(ray),
            ShapeRef::Sphere(shape) => shape.debug_ray_intersect(ray),
            ShapeRef::Rectangle(shape) => shape.debug_ray_intersect(ray),
            ShapeRef::Cube(shape) => shape.debug_ray_intersect(ray),
            ShapeRef::Instance(shape) => shape.debug_ray_intersect(ray),
        }
    }

    fn ray_intersect(&self, idx: PrimIdx, ray: &Ray) -> Option<ItsRecord> {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.ray_intersect(idx, ray),
            ShapeRef::Sphere(shape) => shape.ray_intersect(idx, ray),
            ShapeRef::Rectangle(shape) => shape.ray_intersect(idx, ray),
            ShapeRef::Cube(shape) => shape.ray_intersect(idx, ray),
            ShapeRef::Instance(shape) => shape.ray_intersect(idx, ray),
        }
    }

    fn shadow_ray_intersect(&self, idx: PrimIdx, ray: &ShadowRay) -> bool {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.shadow_ray_intersect(idx, ray),
            ShapeRef::Sphere(shape) => shape.shadow_ray_intersect(idx, ray),
            ShapeRef::Rectangle(shape) => shape.shadow_ray_intersect(idx, ray),
            ShapeRef::Cube(shape) => shape.shadow_ray_intersect(idx, ray),
            ShapeRef::Instance(shape) => shape.shadow_ray_intersect(idx, ray),
        }
    }

    fn bbox(&self, idx: PrimIdx, time_start: Float, time_end: Float) -> Option<Bbox3f> {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.bbox(idx, time_start, time_end),
            ShapeRef::Sphere(shape) => shape.bbox(idx, time_start, time_end),
            ShapeRef::Rectangle(shape) => shape.bbox(idx, time_start, time_end),
            ShapeRef::Cube(shape) => shape.bbox(idx, time_start, time_end),
            ShapeRef::Instance(shape) => shape.bbox(idx, time_start, time_end),
        }
    }

    fn is_emitter(&self) -> bool {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.is_emitter(),
            ShapeRef::Sphere(shape) => shape.is_emitter(),
            ShapeRef::Rectangle(shape) => shape.is_emitter(),
            ShapeRef::Cube(shape) => shape.is_emitter(),
            ShapeRef::Instance(shape) => shape.is_emitter(),
        }
    }

    fn emitter_key(&self) -> Option<EmitterKey> {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.emitter_key(),
            ShapeRef::Sphere(shape) => shape.emitter_key(),
            ShapeRef::Rectangle(shape) => shape.emitter_key(),
            ShapeRef::Cube(shape) => shape.emitter_key(),
            ShapeRef::Instance(shape) => shape.emitter_key(),
        }
    }

    fn emitter<'a, 'b>(&'a self, scene: &'b Scene) -> Option<&'b Emitter> {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.emitter(scene),
            ShapeRef::Sphere(shape) => shape.emitter(scene),
            ShapeRef::Rectangle(shape) => shape.emitter(scene),
            ShapeRef::Cube(shape) => shape.emitter(scene),
            ShapeRef::Instance(shape) => shape.emitter(scene),
        }
    }

    fn set_emitter(&mut self, _emitter: Option<EmitterKey>) {
        panic!("Emitters can't be associated through a ShapeRef")
    }

    fn inverse_area(&self) -> Float {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.inverse_area(),
            ShapeRef::Sphere(shape) => shape.inverse_area(),
            ShapeRef::Rectangle(shape) => shape.inverse_area(),
            ShapeRef::Cube(shape) => shape.inverse_area(),
            ShapeRef::Instance(shape) => shape.inverse_area(),
        }
    }

    fn area(&self) -> Float {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.area(),
            ShapeRef::Sphere(shape) => shape.area(),
            ShapeRef::Rectangle(shape) => shape.area(),
            ShapeRef::Cube(shape) => shape.area(),
            ShapeRef::Instance(shape) => shape.area(),
        }
    }

    fn medium(&self) -> Option<&Medium> {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.medium(),
            ShapeRef::Sphere(shape) => shape.medium(),
            ShapeRef::Rectangle(shape) => shape.medium(),
            ShapeRef::Cube(shape) => shape.medium(),
            ShapeRef::Instance(shape) => shape.medium(),
        }
    }

    fn medium_mut(&mut self) -> Option<&mut Medium> {
        panic!("No mutable access from a ShapeRef");
    }

    fn sample_position(&self, sample: Vector2f) -> PositionRecord {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.sample_position(sample),
            ShapeRef::Sphere(shape) => shape.sample_position(sample),
            ShapeRef::Rectangle(shape) => shape.sample_position(sample),
            ShapeRef::Cube(shape) => shape.sample_position(sample),
            ShapeRef::Instance(shape) => shape.sample_position(sample),
        }
    }

    fn pdf_position(&self, pos_sample: &mut PositionRecord) -> Float {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.pdf_position(pos_sample),
            ShapeRef::Sphere(shape) => shape.pdf_position(pos_sample),
            ShapeRef::Rectangle(shape) => shape.pdf_position(pos_sample),
            ShapeRef::Cube(shape) => shape.pdf_position(pos_sample),
            ShapeRef::Instance(shape) => shape.pdf_position(pos_sample),
        }
    }

    fn sample_direct(&self, direct_light_rec: &mut DirectLightRecord, sample: Vector2f) {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.sample_direct(direct_light_rec, sample),
            ShapeRef::Sphere(shape) => shape.sample_direct(direct_light_rec, sample),
            ShapeRef::Rectangle(shape) => shape.sample_direct(direct_light_rec, sample),
            ShapeRef::Cube(shape) => shape.sample_direct(direct_light_rec, sample),
            ShapeRef::Instance(shape) => shape.sample_direct(direct_light_rec, sample),
        }
    }

    fn pdf_direct(&self, direct_light_rec: &DirectLightRecord) -> Float {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.pdf_direct(direct_light_rec),
            ShapeRef::Sphere(shape) => shape.pdf_direct(direct_light_rec),
            ShapeRef::Rectangle(shape) => shape.pdf_direct(direct_light_rec),
            ShapeRef::Cube(shape) => shape.pdf_direct(direct_light_rec),
            ShapeRef::Instance(shape) => shape.pdf_direct(direct_light_rec),
        }
    }

    fn bsdf(&self) -> &Bsdf {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.bsdf(),
            ShapeRef::Sphere(shape) => shape.bsdf(),
            ShapeRef::Rectangle(shape) => shape.bsdf(),
            ShapeRef::Cube(shape) => shape.bsdf(),
            ShapeRef::Instance(shape) => shape.bsdf(),
        }
    }

    fn bsdf_mut(&mut self) -> &mut Bsdf {
        panic!("No mutable access from a ShapeRef");
    }

    /// Returns the unique id of the configuration used to create the bsdf
    fn config_id(&self) -> TnkiConfigId {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.config_id(),
            ShapeRef::Sphere(shape) => shape.config_id(),
            ShapeRef::Rectangle(shape) => shape.config_id(),
            ShapeRef::Cube(shape) => shape.config_id(),
            ShapeRef::Instance(shape) => shape.config_id(),
        }
    }
}

impl Configurable for ShapeConfig {
    fn id(&self) -> TnkiConfigId {
        match &self {
            ShapeConfig::TriangleMesh(config) => config.id(),
            ShapeConfig::Rectangle(config) => config.id(),
            ShapeConfig::Cube(config) => config.id(),
            ShapeConfig::Sphere(config) => config.id(),
        }
    }
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;
    use crate::{base::configparsing::ui::ConfigurableUi, scene::SceneEdit};
    use std::collections::HashMap;

    impl ConfigurableUi for ShapeConfig {
        fn configurable_ui(
            &mut self,
            ui: &mut egui::Ui,
            ctx: &egui::CtxRef,
            scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            let mut new_config_tuple = None;
            match self {
                ShapeConfig::TriangleMesh(config) => {
                    if config.configurable_ui(ui, ctx, scene_edits) {
                        new_config_tuple =
                            Some((ShapeConfig::TriangleMesh(config.clone()), config.id()));
                    }
                }
                ShapeConfig::Cube(config) => {
                    if config.configurable_ui(ui, ctx, scene_edits) {
                        new_config_tuple = Some((ShapeConfig::Cube(config.clone()), config.id()));
                    }
                }
                ShapeConfig::Rectangle(config) => {
                    if config.configurable_ui(ui, ctx, scene_edits) {
                        new_config_tuple =
                            Some((ShapeConfig::Rectangle(config.clone()), config.id()));
                    }
                }
                ShapeConfig::Sphere(config) => {
                    if config.configurable_ui(ui, ctx, scene_edits) {
                        new_config_tuple = Some((ShapeConfig::Sphere(config.clone()), config.id()));
                    }
                }
            };

            if let Some((new_config, config_id)) = new_config_tuple {
                scene_edits.insert(
                    config_id,
                    Box::new(move |scene: &mut Scene, id: TnkiConfigId| {
                        scene.update_shape(id, new_config)
                    }),
                );
            }

            false
        }
    }
}
