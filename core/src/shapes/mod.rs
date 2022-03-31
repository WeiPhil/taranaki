pub mod aggregate;
pub mod cube;
pub mod instance;
pub mod rectangle;
pub mod sphere;
pub mod trianglemesh;

pub use self::{aggregate::*, cube::*, instance::*, rectangle::*, sphere::*, trianglemesh::*};

use crate::{
    base::{
        bbox::Bbox3f,
        configparsing::TnkiConfigId,
        ray::{Ray, ShadowRay},
        records::{DirectLightRecord, ItsRecord, PositionRecord},
        vector::Vector2f,
        ScalarFloat,
    },
    bsdfs::BsdfKey,
    emitters::Emitter,
    gen_enum_config,
    lighthierarchy::EmitterKey,
    mediums::Medium,
    scene::Scene,
};

/// Primitive index inside a shape (non-unique)
pub type PrimIdx = usize;

/// A generic shape enum to store concrete types that implement the ShapeInterface trait
#[enum_dispatch(ShapeInterface)]
#[derive(Debug, Clone)]
pub enum Shape {
    TriangleMesh,
    Sphere,
    Rectangle,
    Cube,
    Instance,
    Aggregate,
}

gen_enum_config!(ShapeConfig for Shape, {
    TriangleMesh as "obj" : TriangleMeshConfig,
    Rectangle as "rectangle" : RectangleConfig,
    Cube as "cube" : CubeConfig,
    Sphere as "sphere" : SphereConfig,
    Aggregate as "aggregate" : AggregateConfig,
    Instance as "instance" : InstanceConfig,
});

/// A reference wrapper to a generic shape
#[derive(Debug, Clone, Copy)]
pub enum ShapeRef<'shape> {
    TriangleMesh(&'shape TriangleMesh),
    Sphere(&'shape Sphere),
    Rectangle(&'shape Rectangle),
    Cube(&'shape Cube),
    Instance(&'shape Instance),
    Aggregate(&'shape Aggregate),
}

/// A trait that any shape should implement
#[enum_dispatch]
pub trait ShapeInterface {
    /// Returns the number of primitives effectively stored by the shape.
    /// For shapegroups and instances this is then just 1.
    fn stored_prim_num(&self) -> usize;

    /// Returns the effective number of primitives associated with the shape.
    /// For shapegroups and instances this includes any referenced primitives.
    fn effective_prim_num(&self, _scene: &Scene) -> usize;

    /// A ray intersection with the hittable returning a complete record
    fn ray_intersect<'a, 'b>(
        &'a self,
        _idx: PrimIdx, //> non-unique index inside the shape (triangle index for example)
        _ray: &'b Ray,
        _scene: &'a Scene,
    ) -> Option<ItsRecord> {
        unimplemented!()
    }

    /// A shadow ray intersection returning just if there was any intersection
    /// without further information about where and on what
    fn shadow_ray_intersect(&self, _idx: PrimIdx, _ray: &ShadowRay, _scene: &Scene) -> bool {
        unimplemented!()
    }

    /// Returns the enclosing bbox of the hittable between time_start and time_end
    fn bbox(&self, _idx: PrimIdx, _time_start: ScalarFloat, _time_end: ScalarFloat) -> Bbox3f {
        unimplemented!()
    }

    /// Is this an emitter ?
    fn is_emitter(&self) -> bool;

    /// The emitter reference key if any
    fn emitter_key(&self) -> Option<EmitterKey>;

    /// Returns a reference to the associated emitter or None if none are associated
    fn emitter<'a, 'b>(&'a self, _scene: &'b Scene) -> Option<&'b Emitter> {
        unimplemented!()
    }

    /// Sets the associated emitter for this shape or removes it if None is passed
    fn set_emitter(&mut self, _emitter: Option<EmitterKey>) {
        unimplemented!()
    }

    /// Sets the bsdf associated with that shape
    fn set_bsdf(&mut self, _bsdf: BsdfKey) {
        unimplemented!()
    }

    /// The associated bsdf's key
    fn bsdf_key(&self) -> BsdfKey {
        unimplemented!()
    }

    /// Returns the inverse of the total surface area of the shape
    fn inverse_area(&self) -> ScalarFloat {
        unimplemented!()
    }

    /// Returns the total surface area of the shape
    fn area(&self) -> ScalarFloat {
        unimplemented!()
    }

    /// Returns a reference to the underlying medium
    fn medium(&self) -> Option<&Medium> {
        unimplemented!()
    }

    /// Returns a mutable reference to the underlying medium
    fn medium_mut(&mut self) -> Option<&mut Medium> {
        unimplemented!()
    }

    /// Returns the unique id of the configuration used to create this shape
    fn config_id(&self) -> TnkiConfigId;

    /**** Sampling logic *****/

    /** Uniformly samples a position on the shape and returns the sampled position,
     *  the associated shading normal and the probability of sampling that position.
     */
    fn sample_position(&self, _sample: Vector2f) -> PositionRecord {
        unimplemented!()
    }

    /// Returns the probability of sampling the position given by the PositionRecord, fills it and returns the pdf
    fn pdf_position(&self, _pos_sample: &mut PositionRecord) -> ScalarFloat {
        unimplemented!()
    }

    /// Samples the direct illumination for emitter shapes
    fn sample_direct(&self, _direct_light_rec: &mut DirectLightRecord, _sample: Vector2f) {
        unimplemented!()
    }

    /// Returns the probability of sampling the direct illumination on emitter shapes
    fn pdf_direct(&self, _direct_light_rec: &DirectLightRecord) -> ScalarFloat {
        unimplemented!()
    }
}

/** Shape **/

/// Manual dispatching of ShapeRefs to avoid the reimplementation of all the reference variants of the shapes
impl ShapeInterface for ShapeRef<'_> {
    fn stored_prim_num(&self) -> usize {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.stored_prim_num(),
            ShapeRef::Sphere(shape) => shape.stored_prim_num(),
            ShapeRef::Rectangle(shape) => shape.stored_prim_num(),
            ShapeRef::Cube(shape) => shape.stored_prim_num(),
            ShapeRef::Instance(shape) => shape.stored_prim_num(),
            ShapeRef::Aggregate(shape) => shape.stored_prim_num(),
        }
    }

    fn effective_prim_num(&self, scene: &Scene) -> usize {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.effective_prim_num(scene),
            ShapeRef::Sphere(shape) => shape.effective_prim_num(scene),
            ShapeRef::Rectangle(shape) => shape.effective_prim_num(scene),
            ShapeRef::Cube(shape) => shape.effective_prim_num(scene),
            ShapeRef::Instance(shape) => shape.effective_prim_num(scene),
            ShapeRef::Aggregate(shape) => shape.effective_prim_num(scene),
        }
    }

    fn ray_intersect<'a, 'b>(
        &'a self,
        idx: PrimIdx,
        ray: &'b Ray,
        scene: &'a Scene,
    ) -> Option<ItsRecord> {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.ray_intersect(idx, ray, scene),
            ShapeRef::Sphere(shape) => shape.ray_intersect(idx, ray, scene),
            ShapeRef::Rectangle(shape) => shape.ray_intersect(idx, ray, scene),
            ShapeRef::Cube(shape) => shape.ray_intersect(idx, ray, scene),
            ShapeRef::Instance(shape) => shape.ray_intersect(idx, ray, scene),
            ShapeRef::Aggregate(shape) => shape.ray_intersect(idx, ray, scene),
        }
    }

    fn shadow_ray_intersect(&self, idx: PrimIdx, ray: &ShadowRay, scene: &Scene) -> bool {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.shadow_ray_intersect(idx, ray, scene),
            ShapeRef::Sphere(shape) => shape.shadow_ray_intersect(idx, ray, scene),
            ShapeRef::Rectangle(shape) => shape.shadow_ray_intersect(idx, ray, scene),
            ShapeRef::Cube(shape) => shape.shadow_ray_intersect(idx, ray, scene),
            ShapeRef::Instance(shape) => shape.shadow_ray_intersect(idx, ray, scene),
            ShapeRef::Aggregate(shape) => shape.shadow_ray_intersect(idx, ray, scene),
        }
    }

    fn bbox(&self, idx: PrimIdx, time_start: ScalarFloat, time_end: ScalarFloat) -> Bbox3f {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.bbox(idx, time_start, time_end),
            ShapeRef::Sphere(shape) => shape.bbox(idx, time_start, time_end),
            ShapeRef::Rectangle(shape) => shape.bbox(idx, time_start, time_end),
            ShapeRef::Cube(shape) => shape.bbox(idx, time_start, time_end),
            ShapeRef::Instance(shape) => shape.bbox(idx, time_start, time_end),
            ShapeRef::Aggregate(shape) => shape.bbox(idx, time_start, time_end),
        }
    }

    fn is_emitter(&self) -> bool {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.is_emitter(),
            ShapeRef::Sphere(shape) => shape.is_emitter(),
            ShapeRef::Rectangle(shape) => shape.is_emitter(),
            ShapeRef::Cube(shape) => shape.is_emitter(),
            ShapeRef::Instance(shape) => shape.is_emitter(),
            ShapeRef::Aggregate(shape) => shape.is_emitter(),
        }
    }

    fn emitter_key(&self) -> Option<EmitterKey> {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.emitter_key(),
            ShapeRef::Sphere(shape) => shape.emitter_key(),
            ShapeRef::Rectangle(shape) => shape.emitter_key(),
            ShapeRef::Cube(shape) => shape.emitter_key(),
            ShapeRef::Instance(shape) => shape.emitter_key(),
            ShapeRef::Aggregate(shape) => shape.emitter_key(),
        }
    }

    fn emitter<'a, 'b>(&'a self, scene: &'b Scene) -> Option<&'b Emitter> {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.emitter(scene),
            ShapeRef::Sphere(shape) => shape.emitter(scene),
            ShapeRef::Rectangle(shape) => shape.emitter(scene),
            ShapeRef::Cube(shape) => shape.emitter(scene),
            ShapeRef::Instance(shape) => shape.emitter(scene),
            ShapeRef::Aggregate(shape) => shape.emitter(scene),
        }
    }

    fn set_emitter(&mut self, _emitter: Option<EmitterKey>) {
        panic!("Emitters can't be associated through a ShapeRef")
    }

    fn bsdf_key(&self) -> BsdfKey {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.bsdf_key(),
            ShapeRef::Sphere(shape) => shape.bsdf_key(),
            ShapeRef::Rectangle(shape) => shape.bsdf_key(),
            ShapeRef::Cube(shape) => shape.bsdf_key(),
            ShapeRef::Instance(shape) => shape.bsdf_key(),
            ShapeRef::Aggregate(_) => unimplemented!(),
        }
    }

    fn set_bsdf(&mut self, _bsdf: BsdfKey) {
        panic!("Bsdfs can't be associated through a ShapeRef")
    }

    fn inverse_area(&self) -> ScalarFloat {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.inverse_area(),
            ShapeRef::Sphere(shape) => shape.inverse_area(),
            ShapeRef::Rectangle(shape) => shape.inverse_area(),
            ShapeRef::Cube(shape) => shape.inverse_area(),
            ShapeRef::Instance(shape) => shape.inverse_area(),
            ShapeRef::Aggregate(_) => todo!(),
        }
    }

    fn area(&self) -> ScalarFloat {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.area(),
            ShapeRef::Sphere(shape) => shape.area(),
            ShapeRef::Rectangle(shape) => shape.area(),
            ShapeRef::Cube(shape) => shape.area(),
            ShapeRef::Instance(shape) => shape.area(),
            ShapeRef::Aggregate(_) => todo!(),
        }
    }

    fn medium(&self) -> Option<&Medium> {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.medium(),
            ShapeRef::Sphere(shape) => shape.medium(),
            ShapeRef::Rectangle(shape) => shape.medium(),
            ShapeRef::Cube(shape) => shape.medium(),
            ShapeRef::Instance(shape) => shape.medium(),
            ShapeRef::Aggregate(_) => todo!(),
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
            ShapeRef::Aggregate(_) => todo!(),
        }
    }

    fn pdf_position(&self, pos_sample: &mut PositionRecord) -> ScalarFloat {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.pdf_position(pos_sample),
            ShapeRef::Sphere(shape) => shape.pdf_position(pos_sample),
            ShapeRef::Rectangle(shape) => shape.pdf_position(pos_sample),
            ShapeRef::Cube(shape) => shape.pdf_position(pos_sample),
            ShapeRef::Instance(shape) => shape.pdf_position(pos_sample),
            ShapeRef::Aggregate(_) => todo!(),
        }
    }

    fn sample_direct(&self, direct_light_rec: &mut DirectLightRecord, sample: Vector2f) {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.sample_direct(direct_light_rec, sample),
            ShapeRef::Sphere(shape) => shape.sample_direct(direct_light_rec, sample),
            ShapeRef::Rectangle(shape) => shape.sample_direct(direct_light_rec, sample),
            ShapeRef::Cube(shape) => shape.sample_direct(direct_light_rec, sample),
            ShapeRef::Instance(shape) => shape.sample_direct(direct_light_rec, sample),
            ShapeRef::Aggregate(_) => todo!(),
        }
    }

    fn pdf_direct(&self, direct_light_rec: &DirectLightRecord) -> ScalarFloat {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.pdf_direct(direct_light_rec),
            ShapeRef::Sphere(shape) => shape.pdf_direct(direct_light_rec),
            ShapeRef::Rectangle(shape) => shape.pdf_direct(direct_light_rec),
            ShapeRef::Cube(shape) => shape.pdf_direct(direct_light_rec),
            ShapeRef::Instance(shape) => shape.pdf_direct(direct_light_rec),
            ShapeRef::Aggregate(_) => todo!(),
        }
    }

    /// Returns the unique id of the configuration used to create the bsdf
    fn config_id(&self) -> TnkiConfigId {
        match self {
            ShapeRef::TriangleMesh(shape) => shape.config_id(),
            ShapeRef::Sphere(shape) => shape.config_id(),
            ShapeRef::Rectangle(shape) => shape.config_id(),
            ShapeRef::Cube(shape) => shape.config_id(),
            ShapeRef::Instance(shape) => shape.config_id(),
            ShapeRef::Aggregate(_) => todo!(),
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
            match self {
                ShapeConfig::TriangleMesh(config) => config.configurable_ui(ui, ctx, scene_edits),
                ShapeConfig::Cube(config) => config.configurable_ui(ui, ctx, scene_edits),
                ShapeConfig::Rectangle(config) => config.configurable_ui(ui, ctx, scene_edits),
                ShapeConfig::Sphere(config) => config.configurable_ui(ui, ctx, scene_edits),
                ShapeConfig::Aggregate(config) => config.configurable_ui(ui, ctx, scene_edits),
                ShapeConfig::Instance(config) => config.configurable_ui(ui, ctx, scene_edits),
            };

            false
        }
    }
}
