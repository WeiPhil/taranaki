use crate::{
    core::ray::Ray,
    utils::{vector::*, Float},
};
use std::fmt::Display;

#[derive(Debug)]
/// A triangle only stores the indices to the three vertices stored in a some vertex buffer (usually vertex_positions in a TriMesh)
pub struct Triangle {
    pub indexes: [usize; 3],
}

impl Triangle {
    /// Ray-triangle intersection using the Moeller and Trumbore algorithm (https://en.wikipedia.org/wiki/M%C3%B6ller%E2%80%93Trumbore_intersection_algorithm)
    #[inline(always)]
    pub fn ray_intersect(
        p0: &Point3f,
        p1: &Point3f,
        p2: &Point3f,
        ray: &Ray,
        t_min: Float,
        t_max: Float,
    ) -> Option<(Float, Normal3f, Point2f)> {
        let edge1: Vector3f = p1 - p0;
        let edge2: Vector3f = p2 - p0;
        let h: Vector3f = ray.dir().cross(&edge2);

        let det = edge1.dot(&h);
        if det > -1.0e-8 && det < 1.0e-8 {
            return None; // If This ray is parallel to this triangle.
        }
        let f = 1.0 / det;
        let s: Vector3f = ray.origin() - p0;
        let u = f * s.dot(&h);
        if u < 0.0 || u > 1.0 {
            return None;
        }
        let q = s.cross(&edge1);
        let v = f * ray.dir().dot(&q);
        if v < 0.0 || u + v > 1.0 {
            return None;
        }

        // At this stage we can compute t to find out where the intersection point is on the line.
        let t = f * edge2.dot(&q);
        // println!("t_min: {} t_max : {} t : {}", t_min, t_max, t);

        if t > t_min && t < t_max {
            let n = edge1.cross(&edge2).normalize();
            // println!("t_min: {} t_max : {} t : {}", t_min, t_max, t);

            return Some((t, n, Point2f::new(u, v)));
        } else {
            return None;
        }
    }

    #[inline(always)]
    pub fn shadow_ray_intersect(
        p0: &Point3f,
        p1: &Point3f,
        p2: &Point3f,
        ray: &Ray,
        t_min: Float,
        t_max: Float,
    ) -> bool {
        let edge1: Vector3f = p1 - p0;
        let edge2: Vector3f = p2 - p0;
        let h: Vector3f = ray.dir().cross(&edge2);
        let a = edge1.dot(&h);
        if a > -Float::EPSILON && a < Float::EPSILON {
            return false; // This ray is parallel to this triangle.
        }
        let f = 1.0 / a;
        let s: Vector3f = ray.origin() - p0;
        let u = f * s.dot(&h);
        if u < 0.0 || u > 1.0 {
            return false;
        }
        let q = s.cross(&edge1);
        let v = f * ray.dir().dot(&q);
        if v < 0.0 || u + v > 1.0 {
            return false;
        }

        // At this stage we can compute t to find out where the intersection point is on the line.
        let t = f * edge2.dot(&q);

        return t > t_min && t < t_max;
    }
}

/// Printing MovingTriangle
impl Display for Triangle {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "Triangle [ indexes = {:?} ]", self.indexes)
    }
}
