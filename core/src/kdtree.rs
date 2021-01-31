use crate::superslice::Ext;
use crate::{
    bbox::Bbox3f,
    shapes::PrimIdx as InternalPrimIdx,
    shapes::{Shape, ShapePlugin},
    utils::{Float, Int},
};
use std::{fmt::Debug, sync::Arc};

// For debug only
use crate::utils::debug::objdebugger::OBJ_DEBUGGER;

const ITS_COST: Float = 80.0;
const TRAVERSAL_COST: Float = 1.0;
const EMPTY_BONUS: Float = 0.5;
const MAX_DEPTH: Int = -1;
const MAX_PRIMS: usize = 1;

/// BVH internal unique primitive id
type KDTreePrimId = usize;
/// BVH internal shape index
pub type KDTreeShapeIdx = usize;

/// A KD Tree acceleration datastructure for ray intersection using the surface area heuristic (SAH).
/// The implementation in Taranaki is a simple port of PBRT's KD Tree.
#[derive(Debug)]
pub struct KDTree {
    /// List of indices to primitives created during kd-tree construction
    primitive_indices: Vec<KDTreePrimId>,
    /// List of the primitives indices to index into their corresponding shape
    primitive_indices_original: Vec<KDTreePrimId>,
    nodes: Vec<KDNode>,
    num_allocated_nodes: usize,
    next_free_node: usize,
    /// List of the shapes added to the BVH, every shape has an associated number of primitives
    shapes: Vec<Arc<Shape>>,
    /// Shape offsets used to calculate the shapeidx and the shape's non-unique primitive index (e.g triangle_idx)
    shape_offsets: Vec<usize>,
    bbox: Option<Bbox3f>,
}

#[repr(C)]
union KDNodeUnionA {
    /// In case this is an interior node, we store the split position
    split_pos: Float, // Interior
    /// In case this is a leaf node and TypeAndNumPrimOrChild::num_prims is 1
    /// Indexes the one primitive in KdTree::primitives
    one_prim: Int, // Leaf
    /// In case there are more than one primitive the primitives indices are
    /// stored in a slice of KdTree::primitive_indices with the first one beeing
    /// the primitive_indices_offset.
    prim_indices_offset: Int, // Leaf
}

#[repr(C)]
union KDNodeUnionB {
    /// Used to differentiate between interior nodes or leaf nodes.
    /// The 2 low-order bits represent the splitting plane (x -> 0, y -> 1, z -> 2) if the node is an
    /// interior node or 3 if it is a leaf node.  
    axis_or_leaf: Int, // Both
    /// If the node is a leaf node the 30 upper bits represent the number of overlapping primitives
    num_prims: Int, // Leaf
    /// Else if the node is interior, stores the index in  of the child above the split plane
    above_child: Int, // Interior
}

#[derive(Debug, PartialEq, PartialOrd, Clone)]
pub enum EdgeType {
    Start = 0,
    End = 1,
}

#[derive(Debug, Clone)]
pub struct BoundEdge {
    pub t: Float,
    pub prim_num: usize,
    pub edge_type: EdgeType,
}

impl BoundEdge {
    pub fn new(t: Float, prim_num: usize, edge_type: EdgeType) -> Self {
        BoundEdge {
            t,
            prim_num,
            edge_type,
        }
    }
}

impl Default for BoundEdge {
    fn default() -> Self {
        BoundEdge {
            t: 0.0,
            prim_num: 0,
            edge_type: EdgeType::Start,
        }
    }
}

// Note : This is more dense using C unions than using an enum as enums in Rust are tagged and
// would take some additional space to hold the tag.
pub struct KDNode {
    union_a: KDNodeUnionA,
    union_b: KDNodeUnionB,
}

impl Debug for KDNode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.is_leaf() {
            if self.num_prims() != 1 {
                f.write_fmt(format_args!(
                    "KDNode (Leaf) [ prim_indices_offset : {}, num_prims : {} ]",
                    unsafe { self.union_a.prim_indices_offset },
                    self.num_prims()
                ))
            } else {
                f.write_fmt(format_args!("KDNode (Leaf) [ one_prim : {} ]", unsafe {
                    self.union_a.one_prim
                }))
            }
        } else {
            f.write_fmt(format_args!(
                "KDNode (Interior) [ 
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

impl Default for KDNode {
    fn default() -> Self {
        KDNode {
            union_a: KDNodeUnionA { one_prim: -1 },
            union_b: KDNodeUnionB { axis_or_leaf: -1 },
        }
    }
}

impl KDNode {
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
        debug_assert!(axis >= 0 && axis < 3);
        self.union_b.axis_or_leaf = axis;
        // assign the above_child index
        unsafe {
            self.union_b.above_child |= (above_child as Int) << 2;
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

impl KDTree {
    /// Create a new uninitialised KDTree
    pub fn new() -> KDTree {
        KDTree {
            nodes: Vec::new(),
            num_allocated_nodes: 0,
            next_free_node: 0,
            primitive_indices_original: Vec::new(),
            primitive_indices: Vec::new(),
            shapes: Vec::new(),
            shape_offsets: vec![0], // This will have length shape.len()+1
            bbox: None,
        }
    }

    /** Adds a shape to the kd tree. Note that this does not update the kdtree dynamically.
     *  Only thread-safe references to every shape are stored in the BVH
     */
    pub fn add_shape(&mut self, shape: Arc<Shape>) {
        let num_prim_before = *self.shape_offsets.last().unwrap();
        let num_prim_after = num_prim_before + shape.get_num_primitives();
        self.shape_offsets.push(num_prim_after);
        self.primitive_indices_original
            .append(&mut (num_prim_before..num_prim_after).collect());
        self.shapes.push(shape);
    }

    /// Returns the bbox of the queried primitive id or None if non-existent
    pub fn bbox_prim_id(
        shapes: &[Arc<Shape>],
        shape_offsets: &[usize],
        prim_id: KDTreePrimId,
    ) -> Option<Bbox3f> {
        let shape_idx = shape_offsets.lower_bound(&(prim_id + 1)) - 1;
        let prim_idx = prim_id - shape_offsets[shape_idx];
        // We don't support motion blur yet
        shapes[shape_idx].bbox(prim_idx, 0.0, 0.0)
    }

    /// Given a primitive id, finds the shape index and (as a byproduct) the associated non-unique primitive index.
    pub fn get_shape_idx(&self, prim_id: KDTreePrimId) -> (KDTreeShapeIdx, InternalPrimIdx) {
        let shape_idx = self.shape_offsets.lower_bound(&(prim_id + 1)) - 1;
        let prim_idx = prim_id - self.shape_offsets[shape_idx];
        (shape_idx, prim_idx)
    }

    // const std::vector<std::shared_ptr<Primitive>> &p,
    // int isectCost, int traversalCost, Float emptyBonus,
    // int maxPrims, int maxDepth

    /// Builds the KDTree assuming all the shapes have been added and a list of
    /// primitive ids has been generated
    pub fn build(&mut self) {
        info!(
            "Building a KDTree containing {} primitives from {} shapes...",
            self.primitive_indices_original.len(),
            self.shapes.len()
        );

        let max_depth;
        let num_primitives = self.primitive_indices_original.len();
        max_depth = if MAX_DEPTH < 0 {
            (8.0 + 1.3 * (num_primitives as Float).log2()).round() as Int
        } else {
            MAX_DEPTH
        };

        let mut prim_bboxes = Vec::with_capacity(num_primitives);

        // Initialize prim_nums for kd-tree construction
        // TODO : this should simply correspond to a clone of self.primitives_indices_original
        let mut prim_nums = (0..num_primitives).collect::<Vec<_>>();

        // Compute bounds for kd-tree construction
        for &prim_id in prim_nums.iter() {
            let bbox = KDTree::bbox_prim_id(&self.shapes, &self.shape_offsets, prim_id).unwrap();
            if let Some(kdtree_bbox) = &mut self.bbox {
                kdtree_bbox.expand_mut(&bbox);
            } else {
                self.bbox = Some(bbox.clone());
            }
            prim_bboxes.push(bbox);
        }

        // Allocate working memory for kd-tree construction
        // TODO
        let mut prims0 = vec![0; num_primitives];
        let mut prims1 = vec![0; (max_depth as usize + 1) * num_primitives];
        // Create all the bbox boundary edges
        let mut edges: [Vec<BoundEdge>; 3] = [
            vec![BoundEdge::default(); 2 * num_primitives],
            vec![BoundEdge::default(); 2 * num_primitives],
            vec![BoundEdge::default(); 2 * num_primitives],
        ];

        // Start recursive construction of kd-tree
        self.build_recursive(
            0,
            &self.bbox.as_ref().unwrap().clone(),
            &prim_bboxes,
            &mut prim_nums,
            num_primitives,
            max_depth,
            &mut edges,
            &mut prims0,
            &mut prims1,
            0,
        );
        info!("Done!");

        // TODO : debug only
        let mut obj_debugger = OBJ_DEBUGGER.write();
        obj_debugger
            .write(std::path::Path::new("kdtree_bbox.obj"))
            .expect("Couldn't write obj file");

        // println!("{:#?}", self);
        // println!("nodes: {:#?}", self.nodes);
    }

    // A recursive KDTree construction algorithm
    pub fn build_recursive(
        &mut self,
        node_num: usize,
        node_bbox: &Bbox3f,
        prim_bboxes: &[Bbox3f],
        prim_nums: &mut [usize],
        num_primitives: usize,
        depth: Int,
        edges: &mut [Vec<BoundEdge>; 3],
        prims0: &mut [usize],
        prims1: &mut [usize],
        bad_refines: Int,
    ) {
        let mut bad_refines = bad_refines;
        // println!("prim_nums at depth {}: {:?}", depth, prim_nums);
        // Get next free node from nodes array
        assert_eq!(node_num, self.next_free_node);
        // TODO REMOVE ALL THIS ALLOCATION LOGIC (let rust do the work)
        if self.next_free_node == self.num_allocated_nodes {
            let new_num_allocated_nodes = (2 * self.num_allocated_nodes).max(16);
            self.nodes
                .resize_with(new_num_allocated_nodes, || KDNode::default());
            self.num_allocated_nodes = new_num_allocated_nodes;
        }
        self.next_free_node += 1;

        // TODO : For debugging only
        let mut obj_debugger = OBJ_DEBUGGER.write();
        obj_debugger.add_bbox(node_bbox);
        drop(obj_debugger);
        //

        // Initialize leaf nodes if termination criteria is met
        if num_primitives <= MAX_PRIMS || depth == 0 {
            // TODO change to PUSH on nodes so that init creates
            self.nodes[node_num].init_leaf(prim_nums, num_primitives, &mut self.primitive_indices);
            return;
        }

        // Initialize interior node and continue recursion
        // - Choose split axis position for interior node
        let mut best_axis = None;
        let mut best_offset = None;
        let mut best_cost = Float::INFINITY;
        let old_cost = ITS_COST * num_primitives as Float;
        let total_area = node_bbox.surface_area();
        let inv_total_area = 1.0 / total_area;
        let node_extent = node_bbox.extent();
        // choose which axis to split along
        let mut attempts = 0;

        // retrySplit : (goto)
        let mut axis = node_extent.imax();

        loop {
            // Initialize edges for the tested axis for all the primitives
            // overlapping this node's bbox
            for i in 0..num_primitives {
                let prim_num = prim_nums[i];
                let bbox = &prim_bboxes[prim_num];
                edges[axis][2 * i] = BoundEdge {
                    prim_num,
                    t: bbox.min[axis],
                    edge_type: EdgeType::Start,
                };
                edges[axis][2 * i + 1] = BoundEdge {
                    prim_num,
                    t: bbox.max[axis],
                    edge_type: EdgeType::End,
                };
            }
            // sort the edges given their position or, if equal, the starting edge first
            let edge_compare = |edge_a: &BoundEdge, edge_b: &BoundEdge| {
                if edge_a.t == edge_b.t {
                    edge_a.edge_type.partial_cmp(&edge_b.edge_type).unwrap()
                } else {
                    edge_a.t.partial_cmp(&edge_b.t).unwrap()
                }
            };
            // This sort function does not preserve ordering of equal elements.
            // However, the edge_compare function treats the case accordingly
            // Only sort valid edges!
            edges[axis][..2 * num_primitives].sort_unstable_by(edge_compare);

            // println!("**** Depth {}", depth);
            // for i in 0..num_primitives {
            //     println!("{:?}", edges[axis as usize][2 * i]);
            //     println!("{:?}", edges[axis as usize][2 * i + 1]);
            // }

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
                prims0[n0] = edges[best_axis][i].prim_num;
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
        // TODO : AVOID COPYING!!
        // prims below
        let mut prim_nums = (0..prims0.len()).map(|i| prims0[i]).collect::<Vec<_>>();
        // println!("prim_nums (prims0) : {:?}, depth :{}", prim_nums, depth);
        // Build recursively the primitives splitted below
        // TODOs : The approach of reusing prims0 and eges won't work for a parallel implementation
        // A similar approach as for prims1 should be used. Another issue would be the self.next_free_node
        // which would need to be replaced by some atomic integer. DONT CLONE ARRAY!
        self.build_recursive(
            node_num + 1,
            &bbox0,
            prim_bboxes,
            &mut prim_nums, //prims0,
            n0,
            depth - 1,
            edges,
            prims0,
            &mut prims1[num_primitives..], // Since they need to be preserved for the second recursive call
            bad_refines,
        );
        let above_child = self.next_free_node;
        self.nodes[node_num].init_interior(best_axis as Int, above_child as Int, split_pos);
        // prims above
        let mut prim_nums = (0..prims1.len()).map(|i| prims1[i]).collect::<Vec<_>>();

        // println!(
        //     "prim_nums (prims1) : {:?}, depth :{}, above_child :{}",
        //     prim_nums, depth, above_child
        // );

        self.build_recursive(
            above_child,
            &bbox1,
            prim_bboxes,
            &mut prim_nums, //prims1,
            n1,
            depth - 1,
            edges,
            prims0,
            &mut prims1[num_primitives..],
            bad_refines,
        );
    }
}
