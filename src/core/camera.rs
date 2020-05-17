use super::*;
use ray::Ray;
use std::fmt::Display;

pub struct Camera {
    origin: Point3f,
    horizontal: Vector3f,
    vertical: Vector3f,
    lower_left_corner: Point3f,
}

impl Camera {
    pub fn new(
        lookfrom: Point3f,
        lookat: Point3f,
        vup: Vector3f,
        vfov: Float,
        aspect_ratio: Float,
    ) -> Camera {
        let theta = math::to_radians(vfov);
        let half_height = math::tan(theta / 2.0);
        let half_width = aspect_ratio * half_height;

        // w oriented negatively from where we look at so looking at -z in camera space
        let w = (&lookfrom - lookat).normalized();
        let u = vup.cross(&w).normalized();
        let v = w.cross(&u).normalized();

        let lower_left_corner = &lookfrom - half_width * &u - half_height * &v - &w;

        Camera {
            origin: lookfrom,
            horizontal: 2.0 * half_width * u,
            vertical: 2.0 * half_height * v,
            lower_left_corner,
        }
    }

    pub fn get_ray(&self, u: Float, v: Float) -> Ray {
        Ray::new(
            self.origin.clone(),
            &self.lower_left_corner + u * &self.horizontal + v * &self.vertical - &self.origin,
        )
    }
}

/// Printing rays
impl Display for Camera {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "Camera [ origin            = {}
          horizontal        = {} 
          vertical          = {} 
          lower_left_corner = {} ]",
            self.origin, self.horizontal, self.vertical, self.lower_left_corner
        )
    }
}
