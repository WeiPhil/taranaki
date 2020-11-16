use super::{
    bbox::Bbox,
    ray::Ray,
    shapes::ItsRecord,
    shapes::{PrimIdx, Shape},
};
use crate::core::shapes::ShapePlugin;
use crate::superslice::Ext;
use crate::utils::{random::PCG32, Float};
use std::{cmp::Ordering, fmt::Debug, fmt::Display, sync::Arc};

/// BVH internal unique primitive id
type PrimId = usize;
/// BVH internal shape index
type ShapeIdx = usize;

#[derive(Debug)]
pub struct BVH {
    /// The root of the BVH once built otherwise None
    root: Option<BVHElement>,
    /// List of the primitives indices to index into their corresponding shape
    primitives: Vec<PrimId>,
    /// List of the shapes added to the BVH, every shape has an associated number of primitives
    shapes: Vec<Arc<Shape>>,
    /// Shape offsets used to calculate the shapeidx and the shape's non-unique primitive index (e.g triangle_idx)
    shape_offsets: Vec<usize>, //todo add some stats and info about the structure, num shapes, num bbox etc..
}

/// The structure used in the BVH
#[derive(Debug)]
enum BVHElement {
    /// Contains the bbox of the node aswell as pointers to the left and right child
    Node {
        bbox: Bbox,
        left: Box<BVHElement>,
        right: Box<BVHElement>,
    },
    /// Contains the shape id with the index of an internal primitive
    Leaf((ShapeIdx, PrimIdx)),
}

/// Implementation of a simple Bounding Volume Hierarchy (BVH)
impl BVH {
    /// Create a new BVH
    pub fn new() -> BVH {
        BVH {
            root: None,
            primitives: Vec::new(),
            shapes: Vec::new(),
            shape_offsets: vec![0], // This will have length shape.len()+1
        }
    }

    /** Adds a shape to the bvh. Note that this does not update the BVH dynamically.
     *  Only thread-safe references to evry shape are stored in the BVH
     */
    pub fn add_shape(&mut self, shape: Arc<Shape>) -> () {
        let num_prim_before = *self.shape_offsets.last().unwrap();
        let num_prim_after = num_prim_before + shape.get_num_primitives();
        self.shape_offsets.push(num_prim_after);
        self.primitives
            .append(&mut (num_prim_before..num_prim_after).collect());
        self.shapes.push(shape);
    }

    /// Build the BVH with the shape that were added
    pub fn build(&mut self, time_start: Float, time_end: Float, rng: &mut PCG32) -> () {
        info!(
            "Building a BVH containing {} primitives from {} shapes...",
            self.primitives.len(),
            self.shapes.len()
        );
        self.root = Some(BVHElement::new(
            &self,
            self.primitives.clone(), // TODO: for now clone but we can improve this easilly by passing slices
            time_start,
            time_end,
            rng,
        ));
        info!("Done!");
    }

    pub fn ray_intersect(&self, ray: &Ray, t_min: Float, t_max: Float) -> Option<ItsRecord> {
        if let Some(root) = &self.root {
            root.ray_intersect(&self, ray, t_min, t_max)
        } else {
            panic!("The BVH has not yet been built");
        }
    }

    pub fn shadow_ray_intersect(&self, ray: &Ray, t_min: Float, t_max: Float) -> bool {
        if let Some(root) = &self.root {
            root.shadow_ray_intersect(&self, ray, t_min, t_max)
        } else {
            panic!("The BVH has not yet been built");
        }
    }

    pub fn bbox(&self, time_start: Float, time_end: Float) -> Option<Bbox> {
        if let Some(root) = &self.root {
            root.bbox(&self, time_start, time_end)
        } else {
            panic!("The BVH has not yet been built");
        }
    }

    /// Returns the bbox of the queried primitive id or None if non-existent
    pub fn get_bbox(
        &self,
        shape_idx: ShapeIdx,
        prim_idx: PrimIdx,
        time_start: Float,
        time_end: Float,
    ) -> Option<Bbox> {
        self.shapes[shape_idx].bbox(prim_idx, time_start, time_end)
    }

    /// Returns the bbox of the queried primitive id or None if non-existent
    pub fn get_bbox_from_id(
        &self,
        prim_id: PrimId,
        time_start: Float,
        time_end: Float,
    ) -> Option<Bbox> {
        let shape_idx = self.shape_offsets.lower_bound(&(prim_id + 1)) - 1;
        let prim_idx = prim_id - self.shape_offsets[shape_idx];
        self.shapes[shape_idx].bbox(prim_idx, time_start, time_end)
    }

    /// Given a primitive id, finds the shape index and (as a byproduct) the associated non-unique primitive index.
    pub fn get_shape_idx(&self, prim_id: PrimId) -> (ShapeIdx, PrimIdx) {
        let shape_idx = self.shape_offsets.lower_bound(&(prim_id + 1)) - 1;
        let prim_idx = prim_id - self.shape_offsets[shape_idx];
        (shape_idx, prim_idx)
    }
}

impl BVHElement {
    fn new(
        bvh: &BVH,
        mut prim_ids: Vec<PrimId>,
        time_start: Float,
        time_end: Float,
        rng: &mut PCG32,
    ) -> BVHElement {
        let remaining_prims = prim_ids.len();

        // base case
        if remaining_prims == 1 {
            let prim_id = prim_ids.pop().unwrap();
            return BVHElement::Leaf(bvh.get_shape_idx(prim_id));
        }

        let axis = rng.in_range::<usize>(0, 3);

        let box_compare = |prim_a: &PrimId, prim_b: &PrimId| match (
            bvh.get_bbox_from_id(*prim_a, time_start, time_end),
            bvh.get_bbox_from_id(*prim_b, time_start, time_end),
        ) {
            (None, _) => panic!("No bounding box in BVH construction!"),
            (_, None) => panic!("No bounding box in BVH construction!"),
            (Some(a), Some(b)) => a.min()[axis].partial_cmp(&b.min()[axis]).unwrap(),
        };

        if remaining_prims == 2 {
            let mut left_prim_id = prim_ids.pop().unwrap();
            let mut right_prim_id = prim_ids.pop().unwrap();

            // last comparison
            match box_compare(&left_prim_id, &right_prim_id) {
                Ordering::Greater => (std::mem::swap(&mut left_prim_id, &mut right_prim_id)),
                _ => (),
            }

            let bbox = match (
                bvh.get_bbox_from_id(left_prim_id, time_start, time_end),
                bvh.get_bbox_from_id(right_prim_id, time_start, time_end),
            ) {
                (None, _) => panic!("No bounding box in BVH construction!"),
                (_, None) => panic!("No bounding box in BVH construction!"),
                (Some(left_box), Some(right_box)) => left_box.expand(&right_box),
            };

            return BVHElement::Node {
                bbox,
                left: Box::new(BVHElement::Leaf(bvh.get_shape_idx(left_prim_id))),
                right: Box::new(BVHElement::Leaf(bvh.get_shape_idx(right_prim_id))),
            };
        } else {
            // This sort function does not preserve ordering of equal elements.
            // In our case this makes no difference and is hence totally safe.
            prim_ids.sort_unstable_by(box_compare);

            let mid = remaining_prims / 2;

            let left = Box::new(BVHElement::new(
                bvh,
                prim_ids.drain(..mid).collect(),
                time_start,
                time_end,
                rng,
            ));
            let right = Box::new(BVHElement::new(bvh, prim_ids, time_start, time_end, rng));

            let bbox = match (
                left.bbox(bvh, time_start, time_end),
                right.bbox(bvh, time_start, time_end),
            ) {
                (None, _) => panic!("No bounding box in BVH construction!"),
                (_, None) => panic!("No bounding box in BVH construction!"),
                (Some(left_box), Some(right_box)) => left_box.expand(&right_box),
            };

            return BVHElement::Node {
                bbox,
                left: left,
                right: right,
            };
        }
    }
}

impl BVHElement {
    /// Traverses the BVH and returns the intersection in the leaf node
    fn ray_intersect<'a>(
        &'a self,
        bvh: &'a BVH,
        ray: &Ray,
        t_min: Float,
        t_max: Float,
    ) -> Option<ItsRecord> {
        match self {
            BVHElement::Node { bbox, left, right } => {
                let mut hit_record = None;

                // intersects this node? if yes continue to look into childrens
                if bbox.shadow_ray_intersect(ray, t_min, t_max) {
                    let mut closest_so_far = t_max;
                    // we don't set hit_record to rec as at least one of the child will set it correctly

                    // intersect the left first
                    if let Some(left_record) = left.ray_intersect(bvh, ray, t_min, closest_so_far) {
                        closest_so_far = left_record.t;
                        hit_record = Some(left_record);
                    }

                    // intersect the right after
                    if let Some(right_record) = right.ray_intersect(bvh, ray, t_min, closest_so_far)
                    {
                        hit_record = Some(right_record);
                    }
                }
                hit_record
            }
            BVHElement::Leaf((shape_idx, prim_idx)) => {
                bvh.shapes[*shape_idx].ray_intersect(*prim_idx, ray, t_min, t_max)
            }
        }
    }

    fn shadow_ray_intersect(&self, bvh: &BVH, ray: &Ray, t_min: Float, t_max: Float) -> bool {
        match self {
            BVHElement::Node { bbox, left, right } => {
                // not hitting this bbox?
                if !bbox.shadow_ray_intersect(ray, t_min, t_max) {
                    return false;
                }

                // we now check recursively until reaching the node to know if a hit happened really

                // something was hit in the left child, stop
                if left.shadow_ray_intersect(bvh, ray, t_min, t_max) {
                    return true;
                }
                // we still need to check the right node as this node could also return false
                right.shadow_ray_intersect(bvh, ray, t_min, t_max)
            }
            BVHElement::Leaf((shape_idx, prim_idx)) => {
                bvh.shapes[*shape_idx].shadow_ray_intersect(*prim_idx, ray, t_min, t_max)
            }
        }
    }

    fn bbox(&self, bvh: &BVH, time_start: Float, time_end: Float) -> Option<Bbox> {
        match self {
            BVHElement::Node {
                bbox,
                left: _,
                right: _,
            } => Some(bbox.clone()),
            BVHElement::Leaf((shape_idx, prim_idx)) => {
                bvh.get_bbox(*shape_idx, *prim_idx, time_start, time_end)
            }
        }
    }
}

/// Printing BVH
impl Display for BVH {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "BVH [ is_built = {:?}, 
      num_primitives = {:?}
      num_shapes = {:?} ]",
            self.root.is_some(),
            self.primitives.len(),
            self.shapes.len(),
        )
    }
}

/// Debug Printing BVHElement
impl Display for BVHElement {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        let string = match self {
            BVHElement::Node { bbox, left, right } => {
                format!("bbox: {:?} left: {} right: {}", bbox, *left, *right)
            }
            BVHElement::Leaf((shape_idx, prim_idx)) => {
                format!("(Leaf) (shape_idx:{},prim_idx:{})", shape_idx, prim_idx)
            }
        };
        write!(fmt, "BVHElement [ {} ]", string)
    }
}

#[test]
fn bvh_shape_idx_mapping_test() {
    use super::bsdfs::*;
    use super::shapes::primitives::Triangle;
    use super::shapes::*;
    use crate::utils::vector::*;

    let mut bvh = BVH::new();

    let mesh_three_primitives = TriangleMesh::new(
        vec![
            Point3f::new(0.0, 0.0, 0.0),
            Point3f::new(0.0, 1.0, 0.0),
            Point3f::new(1.0, 0.0, 0.0),
            Point3f::new(1.0, 1.0, 0.0),
            Point3f::new(1.0, 2.0, 0.0),
        ],
        vec![
            Triangle { indexes: [0, 1, 3] },
            Triangle { indexes: [0, 3, 2] },
            Triangle { indexes: [2, 3, 4] },
        ],
        None,
        None,
        None,
        Arc::new(Bsdf::Null(Null)),
    );

    let mesh_three_primitives_2 = mesh_three_primitives.clone();

    let mesh_two_primitives = TriangleMesh::new(
        vec![
            Point3f::new(0.0, 0.0, 0.0),
            Point3f::new(0.0, 1.0, 0.0),
            Point3f::new(1.0, 0.0, 0.0),
            Point3f::new(1.0, 1.0, 0.0),
        ],
        vec![
            Triangle { indexes: [0, 1, 3] },
            Triangle { indexes: [0, 3, 2] },
        ],
        None,
        None,
        None,
        Arc::new(Bsdf::Null(Null)),
    );

    // Order of insertion should not matter
    bvh.add_shape(Arc::new(Shape::TriangleMesh(mesh_two_primitives)));
    bvh.add_shape(Arc::new(Shape::TriangleMesh(mesh_three_primitives)));
    bvh.add_shape(Arc::new(Shape::TriangleMesh(mesh_three_primitives_2)));

    assert_eq!(vec![0, 1, 2, 3, 4, 5, 6, 7], bvh.primitives);
    assert_eq!(
        vec![2, 0, 1],
        bvh.shapes
            .iter()
            .map(|s| { s.get_shape_id() })
            .collect::<Vec<_>>()
    );

    // Note that the order is coherent with the insertion of shapes
    assert_eq!(vec![0, 2, 5, 8], bvh.shape_offsets);

    assert_eq!((0, 0), bvh.get_shape_idx(0)); // first triangle of mesh_two_primitives
    assert_eq!((0, 1), bvh.get_shape_idx(1)); // second triangle of mesh_two_primitives
    assert_eq!((1, 0), bvh.get_shape_idx(2)); // first triangle of mesh_three_primitives
    assert_eq!((1, 1), bvh.get_shape_idx(3)); // second triangle of mesh_three_primitives
    assert_eq!((1, 2), bvh.get_shape_idx(4)); // third triangle of mesh_three_primitives
    assert_eq!((2, 0), bvh.get_shape_idx(5)); // first triangle of mesh_three_primitives_2
    assert_eq!((2, 1), bvh.get_shape_idx(6)); // second triangle of mesh_three_primitives_2
    assert_eq!((2, 2), bvh.get_shape_idx(7)); // third triangle of mesh_three_primitives_2
}
