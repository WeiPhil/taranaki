use super::emitters::Emitter;
use crate::{ray::Ray, utils::Float, utils::UInt};
use na::{
    allocator::Allocator, ClosedAdd, ClosedMul, ClosedSub, DefaultAllocator, DimName, Scalar,
    SimdPartialOrd, VectorN, U2, U3,
};
use std::{fmt::Display, iter::Product};

pub type Bbox3f = Bbox<Float, U3>;
pub type Bbox3i = Bbox<UInt, U3>;
pub type Bbox2f = Bbox<Float, U2>;
pub type Bbox2i = Bbox<UInt, U2>;

//// A generic axis aligned bounding box defined by two N-dimensional min and a max points
#[derive(Clone, Debug, PartialEq)]
pub struct Bbox<N, R>
where
    R: DimName,
    N: Scalar + SimdPartialOrd + ClosedAdd + ClosedSub + ClosedMul + Product<N>,
    DefaultAllocator: Allocator<N, R>,
{
    pub min: VectorN<N, R>,
    pub max: VectorN<N, R>,
}

impl<N, R> Bbox<N, R>
where
    R: DimName,
    N: Scalar + SimdPartialOrd + ClosedAdd + ClosedSub + ClosedMul + Product + Product<N>,
    DefaultAllocator: Allocator<N, R>,
{
    /// Creates a new bounding box from two positions (no check is made regarding the validity of the bbox)
    pub fn new(min: VectorN<N, R>, max: VectorN<N, R>) -> Bbox<N, R> {
        Bbox { min, max }
    }

    /// Creates a new collpsed bounding box from a single point
    pub fn new_collapsed(p: VectorN<N, R>) -> Bbox<N, R> {
        Bbox {
            min: p.clone(),
            max: p,
        }
    }

    /// Compute the volume (area in 2D) of the bounding box
    pub fn volume(&self) -> N {
        (self.max.clone() - self.min.clone())
            .iter()
            .cloned()
            .product()
    }

    /// Expand the bounding box to contain another bounding box
    pub fn expand(&self, other: &Bbox<N, R>) -> Bbox<N, R> {
        Bbox::new(self.min.inf(&other.min), self.max.sup(&other.max))
    }

    /// Expand the bounding box to contain another point
    pub fn expand_with(&mut self, p: &VectorN<N, R>) {
        self.min = self.min.inf(&p);
        self.max = self.max.sup(&p);
    }
}

/// Printing Boxes
impl<N, R> Display for Bbox<N, R>
where
    R: DimName,
    N: Scalar + SimdPartialOrd + ClosedAdd + ClosedSub + ClosedMul + Product + Product<N>,
    DefaultAllocator: Allocator<N, R>,
{
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "\nBbox [ min = {:?}
       max = {:?} ]",
            self.min.as_slice(),
            self.max.as_slice()
        )
    }
}

impl Bbox3f {
    pub fn ray_intersect(&self, ray: &Ray, t_min: Float, t_max: Float) -> bool {
        let mut t_min = t_min;
        let mut t_max = t_max;

        for axis in 0..3 {
            let mut t0 = (self.min[axis] - ray.origin()[axis]) * ray.inv_dir()[axis];
            let mut t1 = (self.max[axis] - ray.origin()[axis]) * ray.inv_dir()[axis];
            if ray.inv_dir()[axis] < 0.0 {
                std::mem::swap(&mut t0, &mut t1);
            }

            t_min = if t0 > t_min { t0 } else { t_min };
            t_max = if t1 < t_max { t1 } else { t_max };

            if t_max <= t_min {
                return false;
            }
        }
        true
    }

    pub fn is_emitter(&self) -> bool {
        false
    }

    pub fn emitter(&self) -> &Option<Emitter> {
        &None
    }
}

#[test]
fn bbox_expand() {
    use crate::utils::vector::Point3f;

    let a = Bbox::new(Point3f::new(0.0, -50.0, 0.0), Point3f::new(1.0, 6.0, 1.0));
    let b = Bbox::new(Point3f::new(-2.0, -3.0, 3.0), Point3f::new(2.0, -2.0, 10.0));
    let expanded = Bbox::new(Point3f::new(-2.0, -50.0, 0.0), Point3f::new(2.0, 6.0, 10.0));

    assert_eq!(a.expand(&b), expanded);
}

#[test]
fn bbox_volume() {
    use crate::utils::vector::Point3f;

    let a = Bbox::new(
        crate::utils::vector::Point3f::new(-2.0, -3.0, 3.0),
        Point3f::new(2.0, -2.0, 10.0),
    );
    let product = 28.0;

    assert_eq!(a.volume(), product);

    // While unconventional/incorrect one could also create a bounding box with negative volume
    let a = Bbox::new(Point3f::new(2.0, -2.0, 10.0), Point3f::new(-2.0, -3.0, 3.0));
    let product = -28.0;

    assert_eq!(a.volume(), product);
}
