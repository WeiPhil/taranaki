use super::{
    bbox::Bbox,
    emitters::Emitter,
    hittable::{HitRecord, Hittable},
    primitives::Primitive,
    // scene::Scene,
    // primitives::Primsitive,
    ray::Ray,
};
use crate::utils::{random::PCG32, Float};
use std::{cmp::Ordering, fmt::Display, sync::Arc};

pub struct BVH {
    pub root: BVHElement,
    //todo add some stats and info about the structure, num objects, num bbox etc..
}

pub enum BVHElement {
    Node {
        bbox: Bbox,
        left: Box<BVHElement>,
        right: Box<BVHElement>,
    },
    Leaf(Arc<Primitive>),
}

impl BVH {
    pub fn new(
        objects: Vec<Arc<Primitive>>,
        time_start: Float,
        time_end: Float,
        rng: &mut PCG32,
    ) -> BVH {
        BVH {
            root: BVHElement::new(objects, time_start, time_end, rng),
        }
    }
}

impl BVHElement {
    fn new(
        mut objects: Vec<Arc<Primitive>>,
        time_start: Float,
        time_end: Float,
        rng: &mut PCG32,
    ) -> BVHElement {
        let objects_left = objects.len();

        // base case
        if objects_left == 1 {
            return BVHElement::Leaf(objects.pop().unwrap());
        }

        let axis = rng.in_range::<usize>(0, 3);

        let box_compare = |a: &Arc<Primitive>, b: &Arc<Primitive>| match (
            a.bbox(time_start, time_end),
            b.bbox(time_start, time_end),
        ) {
            (None, _) => panic!("No bounding box in BVH construction!"),
            (_, None) => panic!("No bounding box in BVH construction!"),
            (Some(a), Some(b)) => a.min()[axis].partial_cmp(&b.min()[axis]).unwrap(),
        };

        if objects_left == 2 {
            let mut left_prim = objects.pop().unwrap();
            let mut right_prim = objects.pop().unwrap();

            // last comparison
            match box_compare(&left_prim, &right_prim) {
                Ordering::Greater => (std::mem::swap(&mut left_prim, &mut right_prim)),
                _ => (),
            }

            let bbox = match (
                left_prim.bbox(time_start, time_end),
                right_prim.bbox(time_start, time_end),
            ) {
                (None, _) => panic!("No bounding box in BVH construction!"),
                (_, None) => panic!("No bounding box in BVH construction!"),
                (Some(left_box), Some(right_box)) => left_box.expand(&right_box),
            };

            return BVHElement::Node {
                bbox,
                left: Box::new(BVHElement::Leaf(left_prim)),
                right: Box::new(BVHElement::Leaf(right_prim)),
            };
        } else {
            objects.sort_unstable_by(box_compare);

            let mid = objects_left / 2;

            let left = Box::new(BVHElement::new(
                objects.drain(..mid).collect(),
                time_start,
                time_end,
                rng,
            ));
            let right = Box::new(BVHElement::new(objects, time_start, time_end, rng));

            let bbox = match (
                left.bbox(time_start, time_end),
                right.bbox(time_start, time_end),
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

impl<'a> Hittable for BVHElement {
    fn ray_intersect(&self, ray: &Ray, t_min: Float, t_max: Float) -> Option<HitRecord> {
        match self {
            BVHElement::Node { bbox, left, right } => {
                let mut hit_record = None;

                // intersects this node? if yes continue to look into childrens
                if bbox.shadow_ray_intersect(ray, t_min, t_max) {
                    let mut closest_so_far = t_max;
                    // we don't set hit_record to rec as at least one of the child will set it correctly

                    // intersect the left first
                    if let Some(left_record) = left.ray_intersect(ray, t_min, closest_so_far) {
                        closest_so_far = left_record.t;
                        hit_record = Some(left_record);
                    }

                    // intersect the right after
                    if let Some(right_record) = right.ray_intersect(ray, t_min, closest_so_far) {
                        hit_record = Some(right_record);
                    }
                }
                hit_record
            }
            BVHElement::Leaf(primitive) => {
                // info!("intersected : {}", primitive);
                primitive.ray_intersect(ray, t_min, t_max)
            }
        }
    }

    fn shadow_ray_intersect(&self, ray: &Ray, t_min: Float, t_max: Float) -> bool {
        match self {
            BVHElement::Node { bbox, left, right } => {
                // not hitting this bbox?
                if !bbox.shadow_ray_intersect(ray, t_min, t_max) {
                    return false;
                }

                // we now check recursively until reaching the node to know if a hit happened really

                // something was hit in the left child, stop
                if left.shadow_ray_intersect(ray, t_min, t_max) {
                    return true;
                }
                // we still need to check the right node as this node could also return false
                right.shadow_ray_intersect(ray, t_min, t_max)
            }
            BVHElement::Leaf(primitive) => primitive.shadow_ray_intersect(ray, t_min, t_max),
        }
    }

    fn bbox(&self, time_start: Float, time_end: Float) -> Option<Bbox> {
        match self {
            BVHElement::Node {
                bbox,
                left: _,
                right: _,
            } => Some(bbox.clone()),
            BVHElement::Leaf(primitive) => primitive.bbox(time_start, time_end),
        }
    }

    fn is_emitter(&self) -> bool {
        false
    }
    fn emitter(&self) -> &Option<Emitter> {
        &None
    }
}

/// Printing BVH
impl Display for BVH {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "BVH [ root = {} ]", self.root,)
    }
}

/// Printing BVHElement
impl Display for BVHElement {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        let string = match self {
            BVHElement::Node { bbox, left, right } => {
                format!("bbox: {} left: {} right: {}", bbox, *left, *right)
            }
            BVHElement::Leaf(primitive) => format!("(Leaf) {}", *primitive),
        };
        write!(fmt, "BVHElement [ {} ]", string)
    }
}
