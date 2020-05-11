use super::*;
use std::fmt::Display;

pub struct Ray {
    origin: Point3f,
    dir: Vector3f,
}

impl Ray {
    pub fn new(origin: Point3f, dir: Vector3f) -> Ray {
        Ray { origin, dir }
    }

    /// Ray's o accessor
    pub fn origin(&self) -> &Point3f {
        &self.origin
    }

    /// Ray's o accessor
    pub fn direction(&self) -> &Vector3f {
        &self.dir
    }

    pub fn at(&self, t: Float) -> Point3f {
        &self.origin + Scalar(t) * &self.dir
    }
}

/// Printing arbitrary vectors
impl Display for Ray {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "Ray [ origin = {}
      dir    = {} ]",
            self.origin, self.dir
        )
    }
}
