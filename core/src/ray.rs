use crate::utils::{vector::*, Float};
use std::fmt::Display;

#[derive(Copy, Clone)]
pub struct Ray {
    origin: Point3f,
    dir: Vector3f,
    inv_dir: Vector3f,
    time: Float,
}

impl Ray {
    pub fn new(origin: Point3f, dir: Vector3f, time: Float) -> Ray {
        Ray {
            origin,
            dir,
            inv_dir: Vector3f::new(1.0 / dir.x, 1.0 / dir.y, 1.0 / dir.z),
            time,
        }
    }

    /// Ray's origin
    pub fn origin(&self) -> &Point3f {
        &self.origin
    }

    /// Ray's direction
    pub fn dir(&self) -> &Vector3f {
        &self.dir
    }

    /// Ray's reciprocal direction
    pub fn inv_dir(&self) -> &Vector3f {
        &self.inv_dir
    }

    /// Ray's o accessor
    pub fn time(&self) -> Float {
        self.time
    }

    /// evalute the ray's positio at t
    pub fn at(&self, t: Float) -> Point3f {
        self.origin + t * self.dir
    }

    /// update the position, the direction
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
