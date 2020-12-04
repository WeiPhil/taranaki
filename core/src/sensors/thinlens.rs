use super::SensorPlugin;
use crate::{ray::Ray, samplers::Sampler};
use crate::{
    samplers::SamplerPlugin,
    utils::{vector::*, warp, Float},
};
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
    t_start: Float,
    t_end: Float,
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
            t_start: 0.0,
            t_end: 0.0,
        }
    }

    pub fn with_time(mut self, t_start: Float, t_end: Float) -> Thinlens {
        self.t_start = t_start;
        self.t_end = t_end;
        self
    }
}

impl SensorPlugin for Thinlens {
    fn sample_ray(&self, sample_pos: Point2f, sampler: &mut Sampler) -> Ray {
        let rd = self.lens_radius * warp::square_to_uniform_disk(sampler.next_2d());
        let offset = rd[0] * self.u + rd[1] * self.v;
        let offset = Vector3f::new(offset[0], offset[1], 0.0);
        Ray::new(
            self.origin + offset,
            self.lower_left_corner + sample_pos.x * self.horizontal + sample_pos.y * self.vertical
                - self.origin
                - offset,
            self.t_start + sampler.next() * (self.t_end - self.t_start),
        )
        // todo!()
    }
}

/// Printing rays
impl Display for Thinlens {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "ThinLens [ origin            = {:?}
          horizontal        = {:?} 
          vertical          = {:?} 
          lower_left_corner = {:?} 
          lens_radius       = {} ]",
            self.origin.as_slice(),
            self.horizontal.as_slice(),
            self.vertical.as_slice(),
            self.lower_left_corner.as_slice(),
            self.lens_radius
        )
    }
}
