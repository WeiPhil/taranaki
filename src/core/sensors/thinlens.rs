use super::Sensor;
use crate::core::ray::Ray;
use crate::utils::{vector::*, warp, Float};
use std::fmt::Display;

pub struct Thinlens {
    origin: Point3f,
    horizontal: Vector3f,
    vertical: Vector3f,
    lower_left_corner: Point3f,
    u: Vector3f,
    v: Vector3f,
    _w: Vector3f,
    lens_radius: Float,
}

impl Thinlens {
    pub fn new(
        lookfrom: Point3f,
        lookat: Point3f,
        vup: Vector3f,
        vfov: Float, // vertical field-of-view in degrees
        aspect_ratio: Float,
        aperture: Float,
        focus_dist: Float,
    ) -> Thinlens {
        let lens_radius = aperture / 2.0;
        let theta = vfov.to_radians();
        let half_height = (theta / 2.0).tan();
        let half_width = aspect_ratio * half_height;

        // w oriented negatively from where we look at so looking at -z in camera space
        let w = (lookfrom - lookat).normalize();
        let u = vup.cross(&w).normalize();
        let v = w.cross(&u).normalize();

        let lower_left_corner =
            lookfrom - half_width * focus_dist * u - half_height * focus_dist * v - focus_dist * w;

        Thinlens {
            origin: lookfrom,
            horizontal: 2.0 * half_width * focus_dist * u,
            vertical: 2.0 * half_height * focus_dist * v,
            lower_left_corner,
            u,
            v,
            _w: w,
            lens_radius,
        }
    }
}

impl Sensor for Thinlens {
    fn get_ray(&self, s: Float, t: Float, sample: Point2f) -> Ray {
        let rd = self.lens_radius * warp::square_to_uniform_disk(sample);
        let offset = rd[0] * self.u + rd[1] * self.v;
        let offset = Vector3f::new(offset[0], offset[1], 0.0);
        Ray::new(
            self.origin + offset,
            self.lower_left_corner + s * self.horizontal + t * self.vertical - self.origin - offset,
        )
    }
}

/// Printing rays
impl Display for Thinlens {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "ThinLens [ origin            = {}
          horizontal        = {} 
          vertical          = {} 
          lower_left_corner = {} 
          lens_radius       = {} ]",
            self.origin, self.horizontal, self.vertical, self.lower_left_corner, self.lens_radius
        )
    }
}
