use super::Sensor;
use crate::core::ray::Ray;
use crate::utils::{vector::*, Float};
use std::fmt::Display;

pub struct Perspective {
    origin: Point3f,
    horizontal: Vector3f,
    vertical: Vector3f,
    lower_left_corner: Point3f,
}

impl Perspective {
    #[allow(dead_code)]
    pub fn new(
        lookfrom: Point3f,
        lookat: Point3f,
        vup: Vector3f,
        vfov: Float, // vertical field-of-view in degrees
        aspect_ratio: Float,
    ) -> Perspective {
        let theta = vfov.to_radians();
        let half_height = (theta / 2.0).tan();
        let half_width = aspect_ratio * half_height;

        // w oriented negatively from where we look at so looking at -z in camera space
        let w = (lookfrom - lookat).normalize();
        let u = vup.cross(&w).normalize();
        let v = w.cross(&u).normalize();

        let lower_left_corner = lookfrom - half_width * u - half_height * v - w;

        Perspective {
            origin: lookfrom,
            horizontal: 2.0 * half_width * u,
            vertical: 2.0 * half_height * v,
            lower_left_corner,
        }
    }
}

impl Sensor for Perspective {
    fn get_ray(&self, s: Float, t: Float, _sample: Point2f) -> Ray {
        Ray::new(
            self.origin,
            self.lower_left_corner + s * self.horizontal + t * self.vertical - self.origin,
        )
    }
}

/// Printing rays
impl Display for Perspective {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "Perspective [ origin            = {}
          horizontal        = {} 
          vertical          = {} 
          lower_left_corner = {} ]",
            self.origin, self.horizontal, self.vertical, self.lower_left_corner
        )
    }
}
