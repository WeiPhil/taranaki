use rayon::slice::ParallelSliceMut;

use super::*;
use crate::{
    accel::ShapeAccelInterface,
    base::bbox::Bbox3f,
    base::{ray::ShadowRay, Float, Int},
    gen_struct_config,
    shapes::PrimIdx as InternalPrimIdx,
    shapes::{Shape, ShapeConfig, ShapeInterface},
};
use crate::{base::ray::Ray, base::records::ItsRecord, superslice::Ext};

use std::{fmt::Debug, time::Instant};

const ITS_COST: Float = 80.0;
const TRAVERSAL_COST: Float = 1.0;
const EMPTY_BONUS: Float = 0.5;
const MAX_DEPTH: Int = -1;
const MAX_PRIMS: usize = 1;

/// BVH internal unique primitive id
type KdTreePrimId = usize;
/// BVH internal shape index
pub type KdTreeShapeIdx = usize;

/// A KD Tree acceleration datastructure for ray intersection using the surface area heuristic (SAH).
/// The implementation in Taranaki is a simple port of PBRT's KD Tree.
#[derive(Clone)]
pub struct KdTree {
    /// List of indices to primitives created during kd-tree construction
    primitive_indices: Vec<KdTreePrimId>,
    /// List of nodes contained in the kdtree
    nodes: Vec<KdNode>,
    /// Index of the next free node
    next_free_node: usize,
    /// List of the shapes added to the BVH, every shape has an associated number of primitives
    shapes: ShapeSlab,
    /// List of all the keys
    shape_keys: Vec<ShapeKey>,
    /// Shape offsets used to calculate the shapeidx and the shape's non-unique primitive index (e.g triangle_idx)
    shape_offsets: Vec<usize>,
    /// The bounding box of the entire kdtree
    bbox: Bbox3f,
    /// Configuration id associated with this entity
    /// (Note that the root acceleration data-structure has one assigned even if not generated
    /// through a configuration structure)
    config_id: TnkiConfigId,
}

impl Default for KdTree {
    fn default() -> Self {
        KdTreeConfig::default().into()
    }
}

gen_struct_config!(KdTreeConfig for KdTree, {
    shapes: Vec<ShapeConfig> where "default_shapes" = Vec::new(),
    #[serde(skip)]
    shape_creation : Option<ShapeConfig> where "default_shape_creation" = None,
});

impl Debug for KdTree {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KdTree")
            .field("primitive_indices", &String::from("(omitted)"))
            .field("nodes", &String::from("(omitted)"))
            .field("next_free_node", &String::from("(omitted)"))
            .field("shapes", &String::from("(omitted)"))
            .field("shape_offsets", &String::from("(omitted)"))
            .field("bbox", &self.bbox)
            .finish()
    }
}

#[derive(Clone, Copy)]
#[repr(C)]
union KdNodeUnionA {
    /// In case this is an interior node, we store the split position
    split_pos: Float, // Interior
    /// In case this is a leaf node and KdNodeUnionB::num_prims is 1
    /// Indexes the one primitive in KdTree::primitives
    one_prim: Int, // Leaf
    /// In case there are more than one primitive the primitives indices are
    /// stored in a slice of KdTree::primitive_indices with the first one beeing
    /// the primitive_indices_offset.
    prim_indices_offset: Int, // Leaf
}

#[derive(Clone, Copy)]
#[repr(C)]
union KdNodeUnionB {
    /// Used to differentiate between interior nodes or leaf nodes.
    /// The 2 low-order bits represent the splitting plane (x -> 0, y -> 1, z -> 2) if the node is an
    /// interior node or 3 if it is a leaf node.  
    axis_or_leaf: Int, // Both
    /// If the node is a leaf node the 30 upper bits represent the number of overlapping primitives
    num_prims: Int, // Leaf
    /// Else if the node is interior, stores the index in  of the child above the split plane
    above_child: Int, // Interior
}

#[derive(Debug, PartialEq, PartialOrd, Clone, Eq)]
pub enum EdgeType {
    Start = 0,
    End = 1,
}

#[derive(Debug, Clone)]
pub struct BboxEdge {
    pub t: Float,
    pub prim_num: usize,
    pub edge_type: EdgeType,
}

impl Eq for BboxEdge {}

impl PartialEq for BboxEdge {
    fn eq(&self, other: &Self) -> bool {
        self.t == other.t && self.edge_type == other.edge_type
    }
}

impl PartialOrd for BboxEdge {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        // sort the edges given their position or, if equal, the starting edge first
        if self.t == other.t {
            self.edge_type.partial_cmp(&other.edge_type)
        } else {
            self.t.partial_cmp(&other.t)
        }
    }
}

impl Ord for BboxEdge {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.partial_cmp(other).unwrap()
    }
}

impl BboxEdge {
    pub fn new(t: Float, prim_num: usize, edge_type: EdgeType) -> Self {
        BboxEdge {
            t,
            prim_num,
            edge_type,
        }
    }
}

impl Default for BboxEdge {
    fn default() -> Self {
        BboxEdge {
            t: 0.0,
            prim_num: 0,
            edge_type: EdgeType::Start,
        }
    }
}

// Note : This is more dense using C unions than using an enum as enums in Rust are tagged and
// would take some additional space to hold the tag.
#[derive(Clone)]
pub struct KdNode {
    union_a: KdNodeUnionA,
    union_b: KdNodeUnionB,
}

impl Debug for KdNode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.is_leaf() {
            if self.num_prims() != 1 {
                f.write_fmt(format_args!(
                    "KdNode (Leaf) [ prim_indices_offset : {}, num_prims : {} ]",
                    unsafe { self.union_a.prim_indices_offset },
                    self.num_prims()
                ))
            } else {
                f.write_fmt(format_args!("KdNode (Leaf) [ one_prim : {} ]", unsafe {
                    self.union_a.one_prim
                }))
            }
        } else {
            f.write_fmt(format_args!(
                "KdNode (Interior) [ 
                split_pos : {},
                axis : {},
                above_child : {},
                ]
            ",
                self.split_pos(),
                self.split_axis(),
                self.above_child()
            ))
        }
    }
}

impl Default for KdNode {
    fn default() -> Self {
        KdNode {
            union_a: KdNodeUnionA { one_prim: -1 },
            union_b: KdNodeUnionB { axis_or_leaf: -1 },
        }
    }
}

impl KdNode {
    pub fn init_leaf(
        &mut self,
        prim_nums: &[usize],
        num_prims: usize,
        primitive_indices: &mut Vec<usize>,
    ) {
        // 3 == leaf into 2 lower bits
        self.union_b.axis_or_leaf = 3;
        // assign num prims into upper 30 bits
        unsafe {
            self.union_b.num_prims |= (num_prims as Int) << 2;
        }
        // store primitive ids for leaf node
        match num_prims {
            0 => self.union_a.one_prim = 0,
            1 => self.union_a.one_prim = prim_nums[0] as Int,
            _ => {
                self.union_a.prim_indices_offset = primitive_indices.len() as Int;
                for &i in prim_nums.iter().take(num_prims) {
                    primitive_indices.push(i);
                }
            }
        }
    }

    pub fn init_interior(&mut self, axis: Int, above_child: Int, split_pos: Float) {
        // axis into 2 lower bits
        debug_assert!((0..3).contains(&axis));
        self.union_b.axis_or_leaf = axis;
        // assign the above_child index
        unsafe {
            self.union_b.above_child |= above_child << 2;
        }
        // store the split plane position
        self.union_a.split_pos = split_pos;
    }

    pub fn is_leaf(&self) -> bool {
        unsafe { (self.union_b.axis_or_leaf & 0b11) == 3 }
    }

    /** Leaf node access methods **/
    pub fn num_prims(&self) -> Int {
        unsafe { self.union_b.num_prims >> 2 }
    }

    pub fn one_prim(&self) -> usize {
        unsafe { self.union_a.one_prim as usize }
    }

    pub fn prim_indices_offset(&self) -> usize {
        unsafe { self.union_a.prim_indices_offset as usize }
    }

    /** Interior node access methods **/
    pub fn split_pos(&self) -> Float {
        unsafe { self.union_a.split_pos }
    }

    pub fn split_axis(&self) -> Int {
        unsafe { self.union_b.axis_or_leaf & 0b11 }
    }

    pub fn above_child(&self) -> Int {
        unsafe { self.union_b.above_child >> 2 }
    }
}

struct QueuedNode<'kdtree> {
    node: &'kdtree KdNode,
    node_idx: usize,
    min_t: Float,
    max_t: Float,
}

impl KdTree {
    /// Create a new uninitialised KdTree
    pub fn new_from_shapes(shapes: ShapeSlab, shape_keys: Vec<ShapeKey>) -> KdTree {
        let mut shape_offsets = vec![0];

        // Create adequate shape offsets for the registered shapes
        for (_, shape) in &shapes {
            let num_prim_before = *shape_offsets.last().unwrap();
            let num_prim_after = num_prim_before + shape.stored_prim_num();
            shape_offsets.push(num_prim_after);
        }

        KdTree {
            nodes: vec![Default::default(); 512],
            next_free_node: 0,
            primitive_indices: Vec::new(),
            shapes,
            shape_keys,
            shape_offsets,
            bbox: Bbox3f::empty(),
            config_id: TnkiConfigId::gen(), // Not generated through an associated configuration!
        }
    }

    /// Create a new uninitialised KdTree from a configuration
    pub fn new(config: KdTreeConfig) -> KdTree {
        let config_id = config.id();
        let mut shapes = ShapeSlab::new();
        let mut shape_keys = Vec::with_capacity(config.shapes.len());

        for shape in config.shapes {
            shape_keys.push(shapes.insert(shape.into()));
        }

        let mut shape_offsets = vec![0];

        // Create adequate shape offsets for the registered shapes
        for (_, shape) in &shapes {
            let num_prim_before = *shape_offsets.last().unwrap();
            let num_prim_after = num_prim_before + shape.stored_prim_num();
            shape_offsets.push(num_prim_after);
        }

        KdTree {
            nodes: vec![Default::default(); 512],
            next_free_node: 0,
            primitive_indices: Vec::new(),
            shapes,
            shape_keys,
            shape_offsets,
            bbox: Bbox3f::empty(),
            config_id,
        }
    }

    /// Returns the bbox of the queried primitive id or None if non-existent
    fn bbox_prim_id(&self, prim_id: KdTreePrimId) -> Bbox3f {
        let shape_idx = self.shape_offsets.lower_bound(&(prim_id + 1)) - 1;
        let prim_idx = prim_id - self.shape_offsets[shape_idx];
        // We don't support motion blur yet
        let shape = unsafe { self.shapes.get_unchecked(self.shape_keys[shape_idx]) };
        match shape {
            Shape::Instance(instance) => instance.bbox_instance(prim_idx, 0.0, 0.0, &self.shapes),
            _ => shape.bbox(prim_idx, 0.0, 0.0),
        }
    }

    /// Given a primitive id, finds the shape index and (as a byproduct) the associated non-unique primitive index.
    fn get_shape_idx(&self, prim_id: KdTreePrimId) -> (KdTreeShapeIdx, InternalPrimIdx) {
        let shape_idx = self.shape_offsets.lower_bound(&(prim_id + 1)) - 1;
        let prim_idx = prim_id - self.shape_offsets[shape_idx];
        (shape_idx, prim_idx)
    }

    /// A recursive KdTree construction algorithm
    fn build_recursive(
        &mut self,
        node_num: usize,
        node_bbox: &Bbox3f,
        prim_bboxes: &[Bbox3f],
        prim_nums: &mut [usize],
        num_primitives: usize,
        depth: Int,
        edges: &mut [Vec<BboxEdge>; 3],
        prims0: &mut [usize],
        prims1: &mut [usize],
        bad_refines: Int,
        prims0_aliased: bool,
    ) {
        let mut bad_refines = bad_refines;
        // Get next free node from nodes array
        assert_eq!(node_num, self.next_free_node);
        // realocate more nodes if needed
        let nodes_allocated = self.nodes.len();
        if self.next_free_node == nodes_allocated {
            self.nodes
                .resize_with(2 * nodes_allocated, Default::default);
        }
        self.next_free_node += 1;

        // Initialize leaf nodes if termination criteria is met
        if num_primitives <= MAX_PRIMS || depth == 0 {
            self.nodes[node_num].init_leaf(prim_nums, num_primitives, &mut self.primitive_indices);
            return;
        }

        // Initialize interior node and continue recursion
        // Choose split axis position for interior node
        let mut best_axis = None;
        let mut best_offset = None;
        let mut best_cost = Float::INFINITY;
        let old_cost = ITS_COST * num_primitives as Float;
        let total_area = node_bbox.surface_area();
        let inv_total_area = 1.0 / total_area;
        let node_extent = node_bbox.extent();
        // choose which axis to split along
        let mut attempts = 0;

        let mut axis = node_extent.imax();

        loop {
            // Initialize edges for the tested axis for all the primitives
            // overlapping this node's bbox
            for (i, &prim_num) in prim_nums.iter().enumerate().take(num_primitives) {
                let bbox = &prim_bboxes[prim_num];
                edges[axis][2 * i] = BboxEdge {
                    prim_num,
                    t: bbox.min[axis],
                    edge_type: EdgeType::Start,
                };
                edges[axis][2 * i + 1] = BboxEdge {
                    prim_num,
                    t: bbox.max[axis],
                    edge_type: EdgeType::End,
                };
            }

            // This sort function does not preserve ordering of equal elements.
            // However, the edge_compare function treats the case accordingly
            edges[axis][..2 * num_primitives].par_sort_unstable();

            // Compute the cost for of all the split planes for the current axis to find the best
            let mut prims_below = 0;
            let mut prims_above = num_primitives;
            for i in 0..(2 * num_primitives) {
                // An ending edge indicates we passed the split plane over a primitive
                if edges[axis][i].edge_type == EdgeType::End {
                    prims_above -= 1;
                }
                let edge_pos = edges[axis][i].t;
                // Check that the edge position is contained in the bounding boxe (we can actually split)
                if edge_pos > node_bbox.min[axis] && edge_pos < node_bbox.max[axis] {
                    // Compute the cost for splitting at edge_pos
                    // First get the two candidate child's surface area
                    let axis_1 = (axis + 1) % 3;
                    let axis_2 = (axis + 2) % 3;
                    let below_surface_area = 2.0
                        * (node_extent[axis_1] * node_extent[axis_2]
                            + (edge_pos - node_bbox.min[axis])
                                * (node_extent[axis_1] + node_extent[axis_2]));
                    let above_surface_area = 2.0
                        * (node_extent[axis_1] * node_extent[axis_2]
                            + (node_bbox.max[axis] - edge_pos)
                                * (node_extent[axis_1] + node_extent[axis_2]));
                    // Compute the cost for a split at edge_pos
                    // Given by
                    let p_below = below_surface_area * inv_total_area;
                    let p_above = above_surface_area * inv_total_area;
                    let empty_bonus = if prims_above == 0 || prims_below == 0 {
                        EMPTY_BONUS
                    } else {
                        0.0
                    };
                    let cost = TRAVERSAL_COST
                        + ITS_COST
                            * (1.0 - empty_bonus)
                            * (p_below * prims_below as Float + p_above * prims_above as Float);
                    // Update best choice
                    if cost < best_cost {
                        best_cost = cost;
                        best_axis = Some(axis);
                        best_offset = Some(i);
                    }
                }
                // if we passed a starting edge we can increment the number of
                // primitives below the splitting plane for the next edge
                if edges[axis][i].edge_type == EdgeType::Start {
                    prims_below += 1;
                }
            }

            // If no split position was found but we can still check other axes
            if best_axis.is_none() && attempts < 2 {
                attempts += 1;
                axis = (axis + 1) % 3;
                continue;
            } else {
                break;
            }
        }
        // Sometimes a split can incur a cost that is worse than not splitting at all
        // However, we let a few happen before creating a leaf node as a subsequent split
        // may still improve the cost
        if best_cost > old_cost {
            bad_refines += 1
        }
        // Create leaf if no good splits were found
        if (best_cost > 4.0 * old_cost && num_primitives < 16)
            || best_axis.is_none()
            || bad_refines == 3
        {
            self.nodes[node_num].init_leaf(prim_nums, num_primitives, &mut self.primitive_indices);
            return;
        }

        // Denote primitives to be below or above the splitting position in prims0 and prims1
        let best_offset = best_offset.unwrap();
        let best_axis = best_axis.unwrap();
        let mut n0 = 0;
        for i in 0..best_offset {
            if edges[best_axis][i].edge_type == EdgeType::Start {
                // prims_0 is actually prims_num
                if prims0_aliased {
                    prim_nums[n0] = edges[best_axis][i].prim_num;
                } else {
                    prims0[n0] = edges[best_axis][i].prim_num;
                }
                n0 += 1;
            }
        }
        let mut n1 = 0;
        for i in (best_offset + 1)..(2 * num_primitives) {
            if edges[best_axis][i].edge_type == EdgeType::End {
                prims1[n1] = edges[best_axis][i].prim_num;
                n1 += 1;
            }
        }
        // Recursively initialize children nodes
        // Create corresponding bounding boxes
        let split_pos = edges[best_axis][best_offset].t;
        let mut bbox0 = node_bbox.clone();
        let mut bbox1 = node_bbox.clone();
        bbox0.max[best_axis] = split_pos;
        bbox1.min[best_axis] = split_pos;

        // Build recursively the primitives splitted below
        self.build_recursive(
            node_num + 1,
            &bbox0,
            prim_bboxes,
            // prims0,
            if prims0_aliased { prim_nums } else { prims0 },
            n0,
            depth - 1,
            edges,
            &mut [],
            &mut prims1[num_primitives..], // Since they need to be preserved for the second recursive call
            bad_refines,
            true,
        );
        let above_child = self.next_free_node;
        self.nodes[node_num].init_interior(best_axis as Int, above_child as Int, split_pos);

        // Split the primitives into two distinct sets
        let (prims1_start, prims1_end) = prims1.split_at_mut(num_primitives);

        self.build_recursive(
            above_child,
            &bbox1,
            prim_bboxes,
            prims1_start,
            n1,
            depth - 1,
            edges,
            if prims0_aliased { prim_nums } else { prims0 },
            prims1_end,
            bad_refines,
            false,
        );
    }

    /// Helper function to intersect instances transparently
    fn shape_shadow_ray_intersect(
        &self,
        shape_idx: usize,
        prim_idx: usize,
        ray: &ShadowRay,
    ) -> bool {
        let shape = unsafe { self.shapes.get_unchecked(self.shape_keys[shape_idx]) };
        match shape {
            Shape::Instance(instance) => {
                instance.shadow_ray_intersect_instance(prim_idx, ray, &self.shapes)
            }
            _ => shape.shadow_ray_intersect(prim_idx, ray),
        }
    }

    /// Helper function to intersect instances transparently
    fn shape_ray_intersect<'a, 'b>(
        &'a self,
        shape_idx: usize,
        prim_idx: usize,
        ray: &'b Ray,
    ) -> Option<ItsRecord<'a>> {
        let shape = unsafe { self.shapes.get_unchecked(self.shape_keys[shape_idx]) };
        match shape {
            Shape::Instance(instance) => {
                instance.ray_intersect_instance(prim_idx, ray, &self.shapes)
            }
            _ => shape.ray_intersect(prim_idx, ray),
        }
    }
}

impl ShapeAccelInterface for KdTree {
    /// Returns a reference to a shape from a key without any check (unsafe)
    fn shape(&self, shape_key: ShapeKey) -> &Shape {
        unsafe { self.shapes.get_unchecked(shape_key) }
    }

    // /// Returns a mutable reference to a shape from a key without any check (unsafe)
    // fn shape_mut(&mut self, shape_key: ShapeKey) -> &mut Shape {
    //     unsafe { self.shapes.get_unchecked_mut(shape_key) }
    // }

    // /// Returns a mutable reference to a shape from a key if it exists
    // fn shape_mut_checked(&mut self, shape_key: ShapeKey) -> Option<&mut Shape> {
    //     self.shapes.get_mut(shape_key)
    // }

    // /// Returns a reference to a shape from a key if it exists
    // fn shape_checked(&self, shape_key: ShapeKey) -> Option<&Shape> {
    //     self.shapes.get(shape_key)
    // }

    /// Returns a reference to the shapes
    fn shapes(&self) -> &ShapeSlab {
        &self.shapes
    }

    /// Returns a mutable reference to the shapes and associated keys
    fn shapes_and_keys_mut(&mut self) -> (&mut ShapeSlab, &mut Vec<ShapeKey>) {
        (&mut self.shapes, &mut self.shape_keys)
    }

    /// Returns a mutable reference to the shapes
    fn shapes_mut(&mut self) -> &mut ShapeSlab {
        &mut self.shapes
    }

    /// Removes a shape from the kdtree given its shape key
    fn remove_shape(&mut self, shape_key: ShapeKey) {
        self.shapes.remove(shape_key);
        self.shape_keys.remove(
            self.shape_keys
                .iter()
                .position(|x| *x == shape_key)
                .unwrap(),
        );
        // self.rebuild()
    }

    fn bbox(&self) -> &Bbox3f {
        &self.bbox
    }

    /// Rebuilds the KdTree assuming all the shapes have been added and a list of
    /// primitive ids has been generated and no new shapes has been added
    fn rebuild(&mut self) {
        let mut shape_offsets = vec![0];

        // Create adequate shape offsets for the registered shapes
        for (_, shape) in &self.shapes {
            let num_prim_before = *shape_offsets.last().unwrap();
            let num_prim_after = num_prim_before + shape.stored_prim_num();
            shape_offsets.push(num_prim_after);
        }

        self.shape_offsets = shape_offsets;
        self.nodes = vec![Default::default(); 512];
        self.next_free_node = 0;
        self.primitive_indices = Vec::new();
        self.bbox = Bbox3f::empty();

        self.build();
    }

    /// Builds the KdTree assuming all the shapes have been added and a list of
    /// primitive ids has been generated
    fn build(&mut self) {
        info!(
            "Building a KdTree containing {} primitives from {} shapes...",
            self.shape_offsets.last().unwrap(),
            self.shapes.len()
        );
        if self.shapes.is_empty() {
            warn!("Can't build an empty acceleration data-structure!");
            return;
        }

        let build_time = Instant::now();

        let max_depth;
        let num_primitives = *self.shape_offsets.last().unwrap();

        // Reserve space for the primitives
        self.primitive_indices.reserve(num_primitives);

        max_depth = if MAX_DEPTH < 0 {
            (8.0 + 1.3 * (num_primitives as Float).log2()).round() as Int
        } else {
            MAX_DEPTH
        };

        let mut prim_bboxes = Vec::with_capacity(num_primitives);

        // Initialize prim_nums for kd-tree construction
        // TODO : this should simply correspond to a clone of self.primitives_indices_original
        let mut prim_nums = (0..num_primitives).collect::<Vec<_>>();

        // Compute bbox for kd-tree construction
        for &prim_id in prim_nums.iter() {
            let bbox = self.bbox_prim_id(prim_id);
            self.bbox.expand_mut(&bbox);
            prim_bboxes.push(bbox);
        }

        // Allocate working memory for kd-tree construction
        let mut prims0 = vec![0; num_primitives];
        let mut prims1 = vec![0; (max_depth as usize + 1) * num_primitives];
        // Create all the bbox edges
        let mut edges: [Vec<BboxEdge>; 3] = [
            vec![BboxEdge::default(); 2 * num_primitives],
            vec![BboxEdge::default(); 2 * num_primitives],
            vec![BboxEdge::default(); 2 * num_primitives],
        ];

        // Start recursive construction of kd-tree
        self.build_recursive(
            0,
            &self.bbox.clone(),
            &prim_bboxes,
            &mut prim_nums,
            num_primitives,
            max_depth,
            &mut edges,
            &mut prims0,
            &mut prims1,
            0,
            false,
        );

        let elapsed_time = build_time.elapsed().as_secs();
        if elapsed_time > 60 {
            info!("Done in {}m{}", elapsed_time / 60, elapsed_time % 60);
        } else {
            info!("Done in {}s", elapsed_time);
        }
    }

    /* Intersection Methods */

    fn ray_intersect<'a, 'b>(&'a self, ray: &'b Ray) -> Option<ItsRecord<'a>> {
        if let Some((mut min_t, mut max_t)) = self.bbox.ray_intersect(ray) {
            let mut ray = ray.clone();
            // This should maximum contain the maximum depth of the tree, 64 should be largely enough
            let mut queued_nodes = Vec::with_capacity(64);

            // Keep track of the current's node position
            let mut node_pos = 0;
            let mut node = &self.nodes[0];
            let mut some_its = None;

            loop {
                if ray.max_t < min_t {
                    break;
                }
                // process interior node
                if !node.is_leaf() {
                    // Compute the parametric distance t of the split plane
                    let node_split_pos = node.split_pos();
                    let axis = node.split_axis() as usize;
                    let split_plane_t: Float =
                        (node_split_pos - ray.origin[axis]) * ray.inv_dir[axis];

                    // Check which node to intersect first
                    let close_child;
                    let far_child;
                    // Note the special case where the origin of the ray EXACTLY lies on the split plane
                    let below_closer = (ray.origin[axis] < node_split_pos)
                        || (ray.origin[axis] == node_split_pos && ray.dir[axis] <= 0.0);

                    let close_idx;
                    let far_idx;
                    if below_closer {
                        close_idx = node_pos + 1;
                        far_idx = node.above_child() as usize;
                    } else {
                        close_idx = node.above_child() as usize;
                        far_idx = node_pos + 1;
                    }
                    close_child = &self.nodes[close_idx];
                    far_child = &self.nodes[far_idx];

                    if split_plane_t > max_t || split_plane_t <= 0.0 {
                        node = close_child;
                        node_pos = close_idx;
                    } else if split_plane_t < min_t {
                        node = far_child;
                        node_pos = far_idx;
                    } else {
                        // Queue up the far node
                        queued_nodes.push(QueuedNode {
                            node: far_child,
                            node_idx: far_idx,
                            min_t: split_plane_t,
                            max_t,
                        });
                        node = close_child;
                        node_pos = close_idx;
                        max_t = split_plane_t;
                    }
                } else {
                    // process leaf node
                    let num_primitives = node.num_prims();
                    if num_primitives == 1 {
                        let prim_id = node.one_prim();
                        let (shape_idx, prim_idx) = self.get_shape_idx(prim_id);
                        // Get the potential intersection
                        if let Some(its) = self.shape_ray_intersect(shape_idx, prim_idx, &ray) {
                            ray.max_t = its.t;
                            some_its = Some(its);
                        }
                    } else {
                        // Check for closest hit by updating the ray
                        for i in 0..num_primitives as usize {
                            let prim_id = self.primitive_indices[node.prim_indices_offset() + i];
                            let (shape_idx, prim_idx) = self.get_shape_idx(prim_id);

                            if let Some(its) = self.shape_ray_intersect(shape_idx, prim_idx, &ray) {
                                ray.max_t = its.t;
                                some_its = Some(its);
                            }
                        }
                    }
                    // Get next node
                    if let Some(queued_node) = queued_nodes.pop() {
                        node = queued_node.node;
                        node_pos = queued_node.node_idx;
                        min_t = queued_node.min_t;
                        max_t = queued_node.max_t;
                    } else {
                        break;
                    }
                }
            }
            some_its
        } else {
            None
        }
    }

    fn shadow_ray_intersect(&self, ray: &ShadowRay) -> bool {
        if let Some((mut min_t, mut max_t)) = self.bbox.shadow_ray_intersect(ray) {
            // This should maximum contain the maximum depth of the tree, 64 should be largely enough
            let mut queued_nodes = Vec::with_capacity(64);

            // Keep track of the current's node position
            let mut node_pos = 0;
            let mut node = &self.nodes[0];

            loop {
                // process interior node
                if !node.is_leaf() {
                    // Compute the parametric distance t of the split plane
                    let node_split_pos = node.split_pos();
                    let axis = node.split_axis() as usize;
                    let split_plane_t: Float =
                        (node_split_pos - ray.origin[axis]) * ray.inv_dir[axis];

                    // Check which node to intersect first
                    let close_child;
                    let far_child;
                    // Note the special case where the origin of the ray EXACTLY lies on the split plane
                    let below_closer = (ray.origin[axis] < node_split_pos)
                        || (ray.origin[axis] == node_split_pos && ray.dir[axis] <= 0.0);

                    let close_idx;
                    let far_idx;
                    if below_closer {
                        close_idx = node_pos + 1;
                        far_idx = node.above_child() as usize;
                    } else {
                        close_idx = node.above_child() as usize;
                        far_idx = node_pos + 1;
                    }
                    close_child = &self.nodes[close_idx];
                    far_child = &self.nodes[far_idx];

                    if split_plane_t > max_t || split_plane_t <= 0.0 {
                        node = close_child;
                        node_pos = close_idx;
                    } else if split_plane_t < min_t {
                        node = far_child;
                        node_pos = far_idx;
                    } else {
                        // Queue up the far node
                        queued_nodes.push(QueuedNode {
                            node: far_child,
                            node_idx: far_idx,
                            min_t: split_plane_t,
                            max_t,
                        });
                        node = close_child;
                        node_pos = close_idx;
                        max_t = split_plane_t;
                    }
                } else {
                    // process leaf node
                    let num_primitives = node.num_prims();
                    if num_primitives == 1 {
                        let prim_id = node.one_prim();
                        let (shape_idx, prim_idx) = self.get_shape_idx(prim_id);
                        // Get the potential intersection
                        if self.shape_shadow_ray_intersect(shape_idx, prim_idx, ray) {
                            return true;
                        }
                    } else {
                        // Check for closest hit by updating the ray
                        for i in 0..num_primitives as usize {
                            let prim_id = self.primitive_indices[node.prim_indices_offset() + i];
                            let (shape_idx, prim_idx) = self.get_shape_idx(prim_id);

                            if self.shape_shadow_ray_intersect(shape_idx, prim_idx, ray) {
                                return true;
                            }
                        }
                    }
                    // Get next node
                    if let Some(queued_node) = queued_nodes.pop() {
                        node = queued_node.node;
                        node_pos = queued_node.node_idx;
                        min_t = queued_node.min_t;
                        max_t = queued_node.max_t;
                    } else {
                        break;
                    }
                }
            }
            false
        } else {
            false
        }
    }

    fn config_id(&self) -> TnkiConfigId {
        self.config_id
    }
}

// #[cfg(feature = "gui")]
// mod gui {

//     use std::collections::HashMap;

//     use super::*;
//     use crate::{
//         base::configparsing::ui::ConfigurableUi,
//         scene::{SceneConfig, SceneEdit},
//         shapes::SphereConfig,
//     };

//     impl ConfigurableUi for KdTreeConfig {
//         fn configurable_ui(
//             &mut self,
//             ui: &mut egui::Ui,
//             ctx: &egui::CtxRef,
//             scene_edits: &mut HashMap<TnkiConfigId, SceneEdit>,
//         ) -> bool {
//             egui::CollapsingHeader::new(format!("KdTree"))
//                 .id_source(self.id)
//                 .show(ui, |ui| {
//                     // We make the reasonable assumption than only one shape can be removed per frame
//                     let mut shape_to_delete = None;
//                     for (shape_idx, shape_config) in &mut self.shapes.iter_mut().enumerate() {
//                         ui.horizontal(|ui| {
//                             if ui
//                                 .add(
//                                     egui::Button::new("🗑")
//                                         .text_color(egui::Color32::from_rgb(200, 100, 100)),
//                                 )
//                                 .clicked()
//                             {
//                                 let shape_id = shape_config.id();
//                                 scene_edits.insert(
//                                     shape_id,
//                                     Box::new(|scene, config_id| scene.remove_shape(config_id)),
//                                 );
//                                 shape_to_delete = Some(shape_idx);
//                             }
//                             shape_config.configurable_ui(ui, ctx, scene_edits);
//                         });
//                         ui.separator();
//                     }
//                     if let Some(shape_idx) = shape_to_delete {
//                         self.shapes.remove(shape_idx);
//                     }

//                     SceneConfig::shape_creation_window(
//                         &mut self.shapes,
//                         &mut self.shape_creation,
//                         self.id(),
//                         ctx,
//                         scene_edits,
//                     );

//                     if ui.button("➕ ⬟").on_hover_text("Add a new Shape").clicked()
//                         && self.shape_creation.is_none()
//                     {
//                         self.shape_creation = Some(ShapeConfig::Sphere(SphereConfig::default()));
//                     }
//                 });

//             false
//         }
//     }
// }
