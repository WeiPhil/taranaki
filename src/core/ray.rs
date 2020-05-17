use super::*;
use std::fmt::Display;

// #[derive(Clone)]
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
    pub fn dir(&self) -> &Vector3f {
        &self.dir
    }

    pub fn at(&self, t: Float) -> Point3f {
        &self.origin + t * &self.dir
    }
}

/// Printing rays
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

#[test]
fn at_test() {
    let ray = Ray::new(
        Point3f::from(&[0.0, 0.0, -1.0]),
        Vector3f::from(&[0.0, 0.0, -1.0]),
    );

    assert!(ray.at(2.0).all_close(&Point3f::from(&[0.0, 0.0, -3.0])));
}
