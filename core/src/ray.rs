use crate::utils::{vector::*, Float, INF};
use std::fmt::Display;

/// Epsilon to not self-intersect the geometry at the origin
pub const RAY_EPSILON: Float = 1e-4;
/// Epsilon to not intersect the geometry for which we are testing visibility
pub const SHADOW_RAY_EPSILON: Float = 1e-3;

#[derive(Copy, Clone)]
pub struct Ray {
    /// Ray origin
    pub origin: Point3f,
    /// Ray direction
    pub dir: Vector3f,
    /// Ray reciprocal direction
    pub inv_dir: Vector3f,
    /// Minimum position along the ray
    pub min_t: Float,
    /// Maximum position along the ray
    pub max_t: Float,
    /// Ray time
    pub time: Float,
}

impl Ray {
    /// Creates a new ray with default minimum and maximum t
    pub fn new(origin: Point3f, dir: Vector3f, time: Float) -> Ray {
        Ray {
            origin,
            dir,
            inv_dir: Vector3f::new(1.0 / dir.x, 1.0 / dir.y, 1.0 / dir.z),
            time,
            min_t: RAY_EPSILON,
            max_t: INF,
        }
    }

    /// Creates a new shadow ray with appropriate minimum and maximum t to account for the scene's size
    pub fn new_shadow(
        origin: Point3f,
        dir: Vector3f,
        min_t: Float,
        max_t: Float,
        dist: Float,
    ) -> Ray {
        Ray {
            origin,
            dir,
            inv_dir: Vector3f::new(1.0 / dir.x, 1.0 / dir.y, 1.0 / dir.z),
            time: 0.0,
            min_t: RAY_EPSILON * (1.0 + origin.coords.norm()),
            max_t: dist * (1.0 - SHADOW_RAY_EPSILON),
        }
    }

    /// Evalute the ray's position at t
    pub fn at(&self, t: Float) -> Point3f {
        self.origin + t * self.dir
    }

    /// Update the position, the direction and the reciprocal of the direction
    pub fn update_with(&mut self, origin: Point3f, dir: Vector3f) {
        self.origin = origin;
        self.dir = dir;
        self.inv_dir = Vector3f::new(1.0 / dir.x, 1.0 / dir.y, 1.0 / dir.z);
    }
}

/// Printing rays
impl Display for Ray {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "\nRay [ origin = {:?}
      dir    = {:?} ]",
            self.origin.coords.as_slice(),
            self.dir.as_slice()
        )
    }
}

#[test]
fn at_test() {
    let ray = Ray::new(
        Point3f::new(0.0, 0.0, -1.0),
        Vector3f::new(0.0, 0.0, -1.0),
        0.0,
    );

    println!("{}", ray);

    // assert!(ray.at(2.0).all_close(Vector3f::new(0.0, 0.0, -3.0)));
}
