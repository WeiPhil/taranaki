use super::{
    bbox::Bbox,
    hittable::{HitRecord, Hittable},
    ray::Ray,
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
            shape_offsets: vec![0],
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

    pub fn ray_intersect(&self, ray: &Ray, t_min: Float, t_max: Float) -> Option<HitRecord> {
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
    ) -> Option<HitRecord> {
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
            "BVH [ root = {:?}, 
                primitives = {:?}
                shapes = {:?}
                shape_offsets = {:?}
            ]",
            self.root, self.primitives, self.shapes, self.shape_offsets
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
fn bvh_construction_test() {
    use super::bsdfs::Bsdf;
    use super::bsdfs::Diffuse;
    use super::emitters::ConstantEmitter;
    use super::emitters::Emitter;
    use super::shapes::rectangle;
    use super::shapes::*;
    use crate::utils::vector::*;

    let mut bvh = BVH::new();

    let red = Arc::new(Bsdf::Diffuse(Diffuse::new(Color3f::new(0.65, 0.05, 0.05))));
    let white = Arc::new(Bsdf::Diffuse(Diffuse::new(Color3f::new(0.73, 0.73, 0.73))));
    let green = Arc::new(Bsdf::Diffuse(Diffuse::new(Color3f::new(0.12, 0.45, 0.15))));
    let light = Emitter::Constant(ConstantEmitter::new(Color3f::new(15.0, 15.0, 15.0)));

    let light = Arc::new(Shape::Rectangle(Rectangle::new_as_emitter(
        rectangle::Axis::XZ,
        Vector2f::new(213.0, 343.0),
        Vector2f::new(227.0, 332.0),
        554.0,
        light,
    )));
    bvh.add_shape(light);

    let rectangle = Arc::new(Shape::Rectangle(Rectangle::new(
        rectangle::Axis::YZ,
        Vector2f::new(0.0, 555.0),
        Vector2f::new(0.0, 555.0),
        555.0,
        green,
    )));
    bvh.add_shape(rectangle);

    let rectangle = Arc::new(Shape::Rectangle(Rectangle::new(
        rectangle::Axis::YZ,
        Vector2f::new(0.0, 555.0),
        Vector2f::new(0.0, 555.0),
        0.0,
        red,
    )));
    bvh.add_shape(rectangle);

    let rectangle = Arc::new(Shape::Rectangle(Rectangle::new(
        rectangle::Axis::XZ,
        Vector2f::new(0.0, 555.0),
        Vector2f::new(0.0, 555.0),
        0.0,
        white.clone(),
    )));
    bvh.add_shape(rectangle);

    let rectangle = Arc::new(Shape::Rectangle(Rectangle::new(
        rectangle::Axis::XZ,
        Vector2f::new(0.0, 555.0),
        Vector2f::new(0.0, 555.0),
        555.0,
        white.clone(),
    )));
    bvh.add_shape(rectangle);

    let rectangle = Arc::new(Shape::Rectangle(Rectangle::new(
        rectangle::Axis::XY,
        Vector2f::new(0.0, 555.0),
        Vector2f::new(0.0, 555.0),
        555.0,
        white.clone(),
    )));
    bvh.add_shape(rectangle);

    let cube_one = Arc::new(Shape::Cube(Cube::new(
        Point3f::new(0.0, 0.0, 0.0),
        Point3f::new(165.0, 330.0, 165.0),
        white.clone(),
    )));

    let cube_two = Arc::new(Shape::Cube(Cube::new(
        Point3f::new(0.0, 0.0, 0.0),
        Point3f::new(165.0, 165.0, 165.0),
        white,
    )));

    let cube_one_rot = Arc::new(Shape::InstanceRot(InstanceRot::new(cube_one, 15.0)));
    let cube_one_rot_translated = Arc::new(Shape::Instance(Instance::new(
        cube_one_rot,
        Point3f::new(265.0, 0.0, 295.0),
    )));
    bvh.add_shape(cube_one_rot_translated);

    let cube_two_rot = Arc::new(Shape::InstanceRot(InstanceRot::new(cube_two, -18.0)));
    let cube_two_rot_translated = Arc::new(Shape::Instance(Instance::new(
        cube_two_rot,
        Point3f::new(130.0, 0.0, 65.0),
    )));
    bvh.add_shape(cube_two_rot_translated);

    // println!("{}", bvh);

    let (shape_idx, idx) = bvh.get_shape_idx(0);
    println!(
        "{:?} -> idx {:?}",
        bvh.shapes[shape_idx].get_shape_id(),
        idx
    );
    let (shape_idx, idx) = bvh.get_shape_idx(1);
    println!(
        "{:?} -> idx {:?}",
        bvh.shapes[shape_idx].get_shape_id(),
        idx
    );
    let (shape_idx, idx) = bvh.get_shape_idx(2);
    println!(
        "{:?} -> idx {:?}",
        bvh.shapes[shape_idx].get_shape_id(),
        idx
    );
    let (shape_idx, idx) = bvh.get_shape_idx(3);
    println!(
        "{:?} -> idx {:?}",
        bvh.shapes[shape_idx].get_shape_id(),
        idx
    );
    let (shape_idx, idx) = bvh.get_shape_idx(4);
    println!(
        "{:?} -> idx {:?}",
        bvh.shapes[shape_idx].get_shape_id(),
        idx
    );
    let (shape_idx, idx) = bvh.get_shape_idx(5);
    println!(
        "{:?} -> idx {:?}",
        bvh.shapes[shape_idx].get_shape_id(),
        idx
    );
    let (shape_idx, idx) = bvh.get_shape_idx(6);
    println!(
        "{:?} -> idx {:?}",
        bvh.shapes[shape_idx].get_shape_id(),
        idx
    );
    let (shape_idx, idx) = bvh.get_shape_idx(7);
    println!(
        "{:?} -> idx {:?}",
        bvh.shapes[shape_idx].get_shape_id(),
        idx
    );

    println!("shape_offsets {:?}", bvh.shape_offsets);
    println!("primitives {:?}", bvh.primitives);

    bvh.build(0.0, 1.0, &mut PCG32::new());
}
