pub mod bvh;
pub mod kdtree;
pub mod plain;

use crate::{
    base::{
        bbox::Bbox3f,
        ray::{Ray, ShadowRay},
        records::ItsRecord,
    },
    gen_enum_config,
    shapes::*,
};
use slab::Slab;

pub use self::{bvh::*, kdtree::*, plain::*};

pub type ShapeSlab = Slab<Shape>;
pub type ShapeKey = usize;

/// A generic Bsdf enum to store concrete types that implement the BsdfInterface trait
#[enum_dispatch(ShapeAccelInterface)]
#[derive(Debug, Clone)]
pub enum ShapeAccel {
    KdTree(KdTree),
    Bvh(Bvh),
    Plain(Plain),
}

gen_enum_config!(ShapeAccelConfig for ShapeAccel, {
    KdTree as "kdtree" : KdTreeConfig,
    Bvh as "bvh" : BvhConfig,
    Plain as "plain" : PlainConfig,
});

#[enum_dispatch]
pub trait ShapeAccelInterface {
    /// Returns a reference to a shape from a key without any check (unsafe)
    fn shape(&self, shape_key: ShapeKey) -> &Shape;

    /// Returns a mutable reference to a shape from a key without any check (unsafe)
    fn shape_mut(&mut self, shape_key: ShapeKey) -> &mut Shape;

    /// Returns a mutable reference to a shape from a key if it exists
    fn shape_mut_checked(&mut self, shape_key: ShapeKey) -> Option<&mut Shape>;

    /// Returns a reference to a shape from a key if it exists
    fn shape_checked(&self, shape_key: ShapeKey) -> Option<&Shape>;

    /// Returns a reference to the shapes
    fn shapes(&self) -> &ShapeSlab;

    /// Returns a mutable reference to the shapes and associated keys
    fn shapes_and_keys_mut(&mut self) -> (&mut ShapeSlab, &mut Vec<ShapeKey>);

    /// Returns a mutable reference to the shapes
    fn shapes_mut(&mut self) -> &mut ShapeSlab;

    /// Removes a shape from the kdtree given its shape key
    fn remove_shape(&mut self, shape_key: ShapeKey);

    /// Returns the bbox of the acceleration data-structure, i.e. the bbox that includes all the shapes contained
    fn bbox(&self) -> &Bbox3f;

    /// Rebuilds the shape group
    fn rebuild(&mut self);

    /// Builds the shape group
    fn build(&mut self);

    /* Intersection Methods */

    /// Intersect a ray with the shape group and returns a possible intersection with a primitive
    fn ray_intersect<'a, 'b>(&'a self, ray: &'b Ray) -> Option<ItsRecord<'a>>;

    /// Intersect a shadow ray with the shape group and returns wether any primitive was intersected
    fn shadow_ray_intersect(&self, ray: &ShadowRay) -> bool;

    // Returns the unique id of the configuration used to create this shape group
    // fn config_id(&self) -> TnkiConfigId;
}

// impl Configurable for ShapeAccelConfig {
//     fn id(&self) -> TnkiConfigId {
//         match &self {
//             ShapeAccelConfig::KdTree(config) => config.id(),
//             ShapeAccelConfig::Bvh(config) => config.id(),
//         }
//     }
// }
