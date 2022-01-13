use super::*;
use crate::{
    base::{
        bbox::Bbox3f,
        ray::{Ray, ShadowRay},
        records::ItsRecord,
        Int,
    },
    gen_struct_config,
    shapes::*,
};

use std::fmt::Debug;

/// BVH internal unique primitive id
type BvhPrimId = usize;
/// BVH internal shape index
pub type BvhShapeIdx = usize;

#[derive(Clone, Debug)]
pub struct Bvh {
    /// The referenced shapes
    shapes: Vec<ShapeKey>,

    /// The bounding box of the entire BVH
    bbox: Bbox3f,

    /// Whether the acceleration data-structure is built and valid
    valid: bool,

    /// The primitives index
    primitive_indices: Vec<BvhPrimId>,

    /// The stored nodes in the BVH
    nodes: Vec<BvhNode>,

    /// Number of nodes in the BVH
    node_count: usize,

    /// The number of indexed primitives
    indexed_prim_count: usize,

    /// Configuration id associated with this entity
    /// (Note that the root acceleration data-structure has one assigned even if not generated
    /// through a configuration structure)
    config_id: TnkiConfigId,
}

gen_struct_config!(BvhConfig for Bvh, {
    shapes: Vec<ShapeConfig> = Vec::new(),
    #[serde(skip)]
    shape_creation : Option<ShapeConfig> = None,
});

impl From<BvhConfig> for Bvh {
    /// Create a new plain shape group from a configuration
    fn from(config: BvhConfig) -> Bvh {
        let config_id = config.id();

        Bvh {
            shapes: Vec::new(),
            bbox: Bbox3f::empty(),
            valid: false,
            primitive_indices: Vec::new(),
            nodes: Vec::new(),
            indexed_prim_count: 0,
            node_count: 0,
            config_id,
        }
    }
}

#[derive(Clone)]
struct BvhNode {
    /// The node's bounding box
    bbox: Bbox3f,
    /// The first primitive if a leaf node or, for an interior node, the child
    first_prim_or_child_id: BvhNodeUnion,
    /// The 1st bit indicates wether this node is a leaf (or an interior node)
    /// The 31 upper bits indicate the number of primitives
    is_leaf_and_prim_count: Int,
}

#[derive(Clone, Copy)]
#[repr(C)]
union BvhNodeUnion {
    /// In case this is a leaf node we store the index to the first stored primitive
    first_prim: Int, // Leaf
    /// Otherwise we store the interior's node child id
    child_id: Int, // Interior
}

impl BvhNode {
    pub fn is_leaf(&self) -> bool {
        self.is_leaf_and_prim_count & 0b1 == 1
    }

    pub fn num_prims(&self) -> i32 {
        self.is_leaf_and_prim_count << 1
    }

    pub fn leaf_first_prim(&self) -> i32 {
        assert!(self.is_leaf());
        unsafe { self.first_prim_or_child_id.first_prim }
    }

    pub fn interior_child_id(&self) -> i32 {
        assert!(!self.is_leaf());
        unsafe { self.first_prim_or_child_id.child_id }
    }
}

impl Debug for BvhNode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.is_leaf() {
            f.write_fmt(format_args!(
                "BvhNode (Leaf) [ 
                    bbox : {},
                    first_prim : {}, 
                    num_prims : {} 
                    ]",
                self.bbox,
                self.leaf_first_prim(),
                self.num_prims()
            ))
        } else {
            f.write_fmt(format_args!(
                "BvhNode (Interior) [ 
                    bbox : {},
                    child_id : {}, 
                    num_prims : {} 
                    ]",
                self.bbox,
                self.interior_child_id(),
                self.num_prims()
            ))
        }
    }
}

impl ShapeAccelInterface for Bvh {
    fn set_shapes(&mut self, shapes: Vec<ShapeKey>) {
        self.shapes = shapes;
        self.valid = false;
    }

    fn remove_shape(&mut self, shape: ShapeKey) {
        self.shapes.retain(|&key| key != shape);
        self.valid = false;
    }

    fn remove_shapes(&mut self) -> Vec<ShapeKey> {
        self.shapes.drain(..).collect()
    }

    fn add_shape(&mut self, shape: ShapeKey) {
        self.shapes.push(shape);
        self.valid = false;
    }

    fn shapes(&self) -> &Vec<ShapeKey> {
        &self.shapes
    }

    fn bbox(&self) -> &Bbox3f {
        &self.bbox
    }

    fn build(&mut self, shape_map: &ShapeMap) {
        for &shape_key in &self.shapes {
            let shape = &shape_map[shape_key];
            if let Shape::Instance(instance) = shape {
                self.bbox
                    .expand_mut(&instance.bbox_instance(0.0, 0.0, shape_map))
            } else {
                for i in 0..shape.stored_prim_num() {
                    self.bbox.expand_mut(&shape.bbox(i, 0.0, 0.0));
                }
            }
        }
        self.valid = true;
    }

    /// Bruteforce ray intersection over the stored shapes
    fn ray_intersect<'a, 'b>(&'a self, ray: &'b Ray, scene: &'a Scene) -> Option<ItsRecord<'a>> {
        if let Some((_min_t, _max_t)) = self.bbox.ray_intersect(ray) {
            let mut intersection = None;
            let mut ray = ray.clone();
            for shape in self.shapes.iter().map(|&key| scene.shape(key)) {
                for idx in 0..shape.stored_prim_num() {
                    if let Some(temp_rec) = shape.ray_intersect(idx, &ray, scene) {
                        ray.max_t = temp_rec.t;
                        intersection = Some(temp_rec);
                    }
                }
            }
            intersection
        } else {
            None
        }
    }

    fn shadow_ray_intersect(&self, ray: &ShadowRay, scene: &Scene) -> bool {
        if let Some((_min_t, _max_t)) = self.bbox.shadow_ray_intersect(ray) {
            for shape in self.shapes.iter().map(|&key| scene.shape(key)) {
                for idx in 0..shape.stored_prim_num() {
                    if shape.shadow_ray_intersect(idx, &ray, scene) {
                        return true;
                    }
                }
            }
            false
        } else {
            false
        }
    }

    fn valid(&self) -> bool {
        self.valid
    }

    fn invalidate(&mut self) {
        self.valid = false;
    }

    fn config_id(&self) -> TnkiConfigId {
        self.config_id
    }
}

#[cfg(feature = "gui")]
mod gui {
    use std::collections::HashMap;

    use super::*;
    use crate::{
        base::configparsing::ui::{ConfigurableUi, UpdateWith},
        scene::SceneEdit,
    };

    impl UpdateWith<BvhConfig> for Bvh {}

    impl ConfigurableUi for BvhConfig {
        fn configurable_ui(
            &mut self,
            _ui: &mut egui::Ui,
            _ctx: &egui::CtxRef,
            _scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
        ) -> bool {
            false
        }
    }
}
