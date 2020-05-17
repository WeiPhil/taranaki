use super::*;
use ray::Ray;
use std::fmt::Display;
use vector::*;

pub struct Camera {
    origin: Point3f,
    horizontal: Vector3f,
    vertical: Vector3f,
    lower_left_corner: Point3f,
    u: Vector3f,
    v: Vector3f,
    _w: Vector3f,
    lens_radius: Float,
}

impl Camera {
    pub fn new(
        lookfrom: Point3f,
        lookat: Point3f,
        vup: Vector3f,
        vfov: Float, // vertical field-of-view in degrees
        aspect_ratio: Float,
        aperture: Float,
        focus_dist: Float,
    ) -> Camera {
        let lens_radius = aperture / 2.0;
        let theta = math::to_radians(vfov);
        let half_height = math::tan(theta / 2.0);
        let half_width = aspect_ratio * half_height;

        // w oriented negatively from where we look at so looking at -z in camera space
        let w = (lookfrom - lookat).normalized();
        let u = vup.cross(&w).normalized();
        let v = w.cross(&u).normalized();

        let lower_left_corner =
            lookfrom - half_width * focus_dist * u - half_height * focus_dist * v - focus_dist * w;

        Camera {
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

    pub fn get_ray(&self, s: Float, t: Float, sample: (Float, Float)) -> Ray {
        let disk_point = warp::square_to_uniform_disk(sample);
        let rd = self.lens_radius * Vector3f(disk_point.0, disk_point.1, 0.0);
        let offset = rd.x() * self.u + rd.y() * self.v;
        let offset = Vector3f(offset.x(), offset.y(), 0.0);
        Ray::new(
            self.origin + offset,
            self.lower_left_corner + s * self.horizontal + t * self.vertical - self.origin - offset,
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
