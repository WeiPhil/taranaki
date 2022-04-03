use crate::{
    base::{
        ray::{Ray, ShadowRay},
        vector::*,
        Float, Int, ScalarFloat, UInt,
    },
    gen_struct_config_with_attributes,
};
use na::{ClosedAdd, ClosedMul, ClosedSub, Point, SVector, Scalar, SimdPartialOrd};
use num_traits::Bounded;
use std::{fmt::Display, iter::Product};

pub type Bbox3f = Bbox<Float, 3>;
pub type Bbox3fs = Bbox<ScalarFloat, 3>;
pub type Bbox3i = Bbox<Int, 3>;
pub type Bbox3u = Bbox<UInt, 3>;
pub type Bbox2f = Bbox<Float, 2>;
pub type Bbox2fs = Bbox<ScalarFloat, 2>;
pub type Bbox2f32 = Bbox<f32, 2>;
pub type Bbox2i = Bbox<Int, 2>;
pub type Bbox2u = Bbox<UInt, 2>;

gen_struct_config_with_attributes!(Bbox3fConfig for Bbox3f , {
    min : Point3f = Point3f::new(0.0,0.0,0.0),
    max : Point3f = Point3f::new(0.0,0.0,0.0)
});

gen_struct_config_with_attributes!(Bbox3iConfig for Bbox3i, {
    min : Point3i = Point3i::new(0,0,0),
    max : Point3i = Point3i::new(0,0,0)
});

gen_struct_config_with_attributes!(Bbox3uConfig for Bbox3u, {
    min : Point3u = Point3u::new(0u32,0,0),
    max : Point3u = Point3u::new(0u32,0,0)
});

gen_struct_config_with_attributes!(Bbox2fConfig for Bbox2f, {
    min : Point2f = Point2f::new(0.0,0.0),
    max : Point2f = Point2f::new(0.0,0.0)
});

gen_struct_config_with_attributes!(Bbox2iConfig for Bbox2i, {
    min: Point2i = Point2i::new(0,0),
    max : Point2i = Point2i::new(0,0)
});

gen_struct_config_with_attributes!(Bbox2uConfig for Bbox2u, {
    min : Point2u = Point2u::new(0u32,0),
    max : Point2u = Point2u::new(0u32,0)
});

//// A generic axis aligned bounding box defined by two R-dimensional min and a max points
#[derive(Clone, Debug, PartialEq)]
pub struct Bbox<T, const R: usize>
where
    T: Scalar + SimdPartialOrd + ClosedAdd + ClosedSub + ClosedMul + Product<T>,
{
    pub min: Point<T, R>,
    pub max: Point<T, R>,
}

impl<T, const R: usize> Bbox<T, R>
where
    T: Scalar
        + SimdPartialOrd
        + ClosedAdd
        + ClosedSub
        + ClosedMul
        + Product
        + Product<T>
        + PartialOrd
        + Bounded,
{
    /// Creates a new bounding box from two positions (no check is made regarding the validity of the bbox)
    pub fn new(min: Point<T, R>, max: Point<T, R>) -> Bbox<T, R> {
        Bbox { min, max }
    }

    /// Creates a new empty box where the min is set to the maximum of the underlying type and vice-versa
    pub fn empty() -> Bbox<T, R> {
        Bbox {
            min: Bounded::max_value(),
            max: Bounded::min_value(),
        }
    }

    /// Creates a new collapsed bounding box from a single point
    pub fn new_collapsed(p: Point<T, R>) -> Bbox<T, R> {
        Bbox {
            min: p.clone(),
            max: p,
        }
    }

    /// Compute the volume (area for Bbox2) of the bounding box
    pub fn volume(&self) -> T {
        self.extent().iter().cloned().product()
    }

    /// Compute the diagonal of the bounding box
    pub fn extent(&self) -> SVector<T, R> {
        self.max.clone() - self.min.clone()
    }

    /// Expand the bounding box to contain another bounding box
    pub fn expand(&self, other: &Bbox<T, R>) -> Bbox<T, R> {
        Bbox::new(self.min.inf(&other.min), self.max.sup(&other.max))
    }

    /// Expand the bounding box to contain another bounding box (mutable self version)
    pub fn expand_mut(&mut self, other: &Bbox<T, R>) {
        self.min = self.min.inf(&other.min);
        self.max = self.max.sup(&other.max);
    }

    /// Return the intersection between two bounding boxes
    pub fn intersect(&self, other: &Bbox<T, R>) -> Bbox<T, R> {
        Bbox::new(self.min.sup(&other.min), self.max.inf(&other.max))
    }

    /// Return the intersection between two bounding boxes (mutable self version)
    pub fn intersect_mut(&mut self, other: &Bbox<T, R>) {
        self.min = self.min.sup(&other.min);
        self.max = self.max.inf(&other.max);
    }

    /// Expand the bounding box to contain another point
    pub fn expand_with(&mut self, p: &Point<T, R>) {
        self.min = self.min.inf(p);
        self.max = self.max.sup(p);
    }

    /// Checks if a given point is inside the bbox (including the bounds)
    pub fn contains_inclusive(&self, p: &Point<T, R>) -> bool {
        for ((min, max), component) in self.min.iter().zip(self.max.iter()).zip(p.iter()) {
            if component < min || component > max {
                return false;
            }
        }
        true
    }

    /// Checks if a given point is inside the bbox (excluding the bounds)
    pub fn contains_exclusive(&self, p: &Point<T, R>) -> bool {
        for ((min, max), component) in self.min.iter().zip(self.max.iter()).zip(p.iter()) {
            if component <= min || component >= max {
                return false;
            }
        }
        true
    }
}

/// Safe conversion from unsigned integer bbox
impl From<Bbox2u> for Bbox2i {
    fn from(bbox: Bbox2u) -> Self {
        Bbox2i::new(
            Point2i::new(bbox.min.x as Int, bbox.min.y as Int),
            Point2i::new(bbox.max.x as Int, bbox.max.y as Int),
        )
    }
}

/// Safe conversion from unsigned integer bbox
impl From<Bbox3u> for Bbox3i {
    fn from(bbox: Bbox3u) -> Self {
        Bbox3i::new(
            Point3i::new(bbox.min.x as Int, bbox.min.y as Int, bbox.min.z as Int),
            Point3i::new(bbox.max.x as Int, bbox.max.y as Int, bbox.max.z as Int),
        )
    }
}

impl<T, const R: usize> Display for Bbox<T, R>
where
    T: Scalar + SimdPartialOrd + ClosedAdd + ClosedSub + ClosedMul + Product + Product<T>,
{
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "\nBbox [ min = {:?}
       max = {:?} ]",
            self.min.coords.as_slice(),
            self.max.coords.as_slice()
        )
    }
}

impl Bbox3fs {
    /// Intersect a ray with a bounding box and returns the max and min t if an intersection was found
    pub fn ray_intersect(&self, ray: &Ray) -> Option<(ScalarFloat, ScalarFloat)> {
        let mut min_t = ray.min_t;
        let mut max_t = ray.max_t;

        for axis in 0..3 {
            let mut t0 = (self.min[axis] - ray.origin[axis]) * ray.inv_dir[axis];
            let mut t1 = (self.max[axis] - ray.origin[axis]) * ray.inv_dir[axis];
            if ray.inv_dir[axis] < 0.0 {
                std::mem::swap(&mut t0, &mut t1);
            }

            min_t = if t0 > min_t { t0 } else { min_t };
            max_t = if t1 < max_t { t1 } else { max_t };

            if max_t <= min_t {
                return None;
            }
        }
        Some((min_t, max_t))
    }

    /// Intersect a shadow ray with a bounding box and returns the max and min t if an intersection was found
    pub fn shadow_ray_intersect(&self, ray: &ShadowRay) -> Option<(ScalarFloat, ScalarFloat)> {
        let mut min_t = ray.min_t;
        let mut max_t = ray.max_t;

        for axis in 0..3 {
            let mut t0 = (self.min[axis] - ray.origin[axis]) * ray.inv_dir[axis];
            let mut t1 = (self.max[axis] - ray.origin[axis]) * ray.inv_dir[axis];
            if ray.inv_dir[axis] < 0.0 {
                std::mem::swap(&mut t0, &mut t1);
            }

            min_t = if t0 > min_t { t0 } else { min_t };
            max_t = if t1 < max_t { t1 } else { max_t };

            if max_t <= min_t {
                return None;
            }
        }
        Some((min_t, max_t))
    }

    /// Returns one of the corner of the bounding box using the three lower bits
    /// of corner (u8)
    pub fn corner(&self, corner: u8) -> Point3f {
        Point3f::new(
            if corner & 1 == 0 {
                self.min.coords.x
            } else {
                self.max.x
            },
            if corner & 2 == 0 {
                self.min.y
            } else {
                self.max.y
            },
            if corner & 4 == 0 {
                self.min.z
            } else {
                self.max.z
            },
        )
    }

    /// Compute the surface area of the bounding box
    pub fn surface_area(&self) -> ScalarFloat {
        let extent = self.extent();
        2.0 * (extent.x * extent.y + extent.x * extent.z + extent.y * extent.z)
    }
}

#[test]
fn bbox_expand() {
    use crate::base::vector::Point3f;

    let a = Bbox::new(Point3f::new(0.0, -50.0, 0.0), Point3f::new(1.0, 6.0, 1.0));
    let b = Bbox::new(Point3f::new(-2.0, -3.0, 3.0), Point3f::new(2.0, -2.0, 10.0));
    let expanded = Bbox::new(Point3f::new(-2.0, -50.0, 0.0), Point3f::new(2.0, 6.0, 10.0));

    assert_eq!(a.expand(&b), expanded);
}

#[test]
fn bbox_volume() {
    use crate::base::vector::Point3f;

    let a = Bbox::new(
        crate::base::vector::Point3f::new(-2.0, -3.0, 3.0),
        Point3f::new(2.0, -2.0, 10.0),
    );
    let product = 28.0;

    assert_eq!(a.volume(), product);

    // While unconventional/incorrect one could also create a bounding box with negative volume
    let a = Bbox::new(Point3f::new(2.0, -2.0, 10.0), Point3f::new(-2.0, -3.0, 3.0));
    let product = -28.0;

    assert_eq!(a.volume(), product);
}

#[test]
fn bbox_intersect() {
    use crate::base::vector::Point2f;

    let a = Bbox::new(Point2f::new(0.0, 0.0), Point2f::new(10.0, 8.0));
    let b = Bbox::new(Point2f::new(1.0, 0.5), Point2f::new(12.0, 6.0));
    let intersected = Bbox::new(Point2f::new(1.0, 0.5), Point2f::new(10.0, 6.0));

    assert_eq!(a.intersect(&b), intersected);
}

#[test]
fn bbox_inclustion() {
    use crate::base::vector::{Point2f, Point2i};

    let a = Bbox::new(Point2f::new(0.0, 0.0), Point2f::new(10.0, 8.0));

    assert!(!a.contains_exclusive(&Point2f::new(0.0, 0.0)));
    assert!(a.contains_inclusive(&Point2f::new(0.0, 0.0)));
    assert!(!a.contains_exclusive(&Point2f::new(10.0, 8.0)));
    assert!(a.contains_inclusive(&Point2f::new(10.0, 8.0)));
    assert!(a.contains_exclusive(&Point2f::new(0.0004, 5.0)));
    assert!(a.contains_inclusive(&Point2f::new(0.0004, 5.0)));
    assert!(a.contains_exclusive(&Point2f::new(9.0, 3.0)));
    assert!(a.contains_inclusive(&Point2f::new(9.0, 3.0)));

    let a = Bbox::new(Point2i::new(0, 0), Point2i::new(10, 8));

    assert!(!a.contains_exclusive(&Point2i::new(0, 0)));
    assert!(a.contains_inclusive(&Point2i::new(0, 0)));
    assert!(!a.contains_exclusive(&Point2i::new(10, 8)));
    assert!(a.contains_inclusive(&Point2i::new(10, 8)));
    assert!(a.contains_exclusive(&Point2i::new(1, 5)));
    assert!(a.contains_inclusive(&Point2i::new(1, 5)));
    assert!(a.contains_exclusive(&Point2i::new(9, 3)));
    assert!(a.contains_inclusive(&Point2i::new(9, 3)));
}
