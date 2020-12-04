use env_logger::init_from_env;
use na::{Point3, Point4};

use super::SensorPlugin;
use crate::{
    film::Film,
    utils::{vector::*, Float},
};
use crate::{ray::Ray, samplers::Sampler};
use std::fmt::Display;

pub struct Perspective {
    /// Transformation to be applied to any ray sent by the camera
    camera_to_world: Transform3f,
    /// Transformation from normalized image plane coordinates to camera space.
    sample_to_camera: Transform3f,
    /// Transformation from camera space to normalized image plane coordinates.
    camera_to_sample: Transform3f,
}

impl Perspective {
    #[rustfmt::skip]
    pub fn new(film: &Film, camera_to_world: Transform3f, fov: Float) -> Perspective {
        let z_near = 0.0001;
        let z_far = 10000.0;

        let aspect_ratio = film.cropped_res.x as Float / film.cropped_res.y as Float;

        // A perspective projection transform to transform the perspective frustum into a cube
        let perspective = Transform3f::from_matrix_unchecked(Matrix4f::new_perspective_rh(
            aspect_ratio,
            fov.to_radians(),
            z_near,
            z_far,
        ));

        println!("perspective {}",perspective.matrix());

        // After projecting into clip space we rescale the image space between 0 and 1 and make sure
        // the top left corner of the image space corresponds to (0,0) and the bottom right to (1,1)
        let to_ndc = Transform3f::from_matrix_unchecked(
            Matrix4f::new_nonuniform_scaling(&Vector3f::new(0.5, -0.5 * aspect_ratio, 1.0))
                * Matrix4f::new_translation(&Vector3f::new(1.0, -1.0 / aspect_ratio, 0.0)),
        );

        /* Applies a perspective projection followed by a translation and
        scaling factor to land in normalized device coordinates (NDC) between 0 and 1. */
        let camera_to_sample = to_ndc * perspective;
        let sample_to_camera = camera_to_sample.inverse();

        Perspective {
            camera_to_world,
            sample_to_camera,
            camera_to_sample,
        }
    }
}

impl SensorPlugin for Perspective {
    /// Samples a ray for a sample position on the normalized image plane
    fn sample_ray(&self, sample_pos: Point2f, _sampler: &mut Sampler) -> Ray {
        let near_p = self.sample_to_camera * Point3::<Float>::new(sample_pos.x, sample_pos.y, 0.0);

        let origin = self.camera_to_world * Point3::<Float>::new(0.0, 0.0, 0.0);

        let dir = self.camera_to_world * (near_p - Point3::<Float>::new(0.0, 0.0, 0.0)).normalize();

        // Create a new ray at passing through the near_p point on the plane
        // and transform it to world coordinate
        Ray::new(Point3f::new(origin.x, origin.y, origin.z), dir, 0.0)
    }
}

/// Printing rays
impl Display for Perspective {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "Perspective [ camera_to_world = {},
             sample_to_camera = {},
             camera_to_sample = {} ]",
            self.camera_to_world.matrix(),
            self.sample_to_camera.matrix(),
            self.camera_to_sample.matrix(),
        )
    }
}
