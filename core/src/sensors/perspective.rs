use super::SensorPlugin;
use crate::{
    film::{Film, FilmConfig},
    gen_struct_config,
    ray::Ray,
    samplers::Sampler,
    utils::{
        transform::{Matrix4f, Transform3f, TransformSequenceConfig},
        vector::*,
        Float,
    },
};
use std::{fmt::Display, sync::Arc};

pub struct Perspective {
    /// The film on which the image will be displayed
    film: Arc<Film>,
    /// Transformation to be applied to any ray sent by the camera
    camera_to_world: Transform3f,
    /// Transformation from normalized image plane coordinates to camera space.
    sample_to_camera: Transform3f,
    /// Transformation from camera space to normalized image plane coordinates.
    camera_to_sample: Transform3f,
}

gen_struct_config!(PerspectiveConfig for Perspective, {
    film : FilmConfig where "default_film" = FilmConfig::default(),
    to_world: TransformSequenceConfig where "default_to_world" = TransformSequenceConfig::default(),
    fov : Float where "default_fov" = 30.0,
});

impl Perspective {
    pub fn new(config: PerspectiveConfig) -> Perspective {
        let film: Film = config.film.into();

        let z_near = 0.0001;
        let z_far = 10000.0;

        // A perspective projection transform to transform the perspective frustum into a cube
        let perspective = Transform3f::from_matrix_unchecked(Matrix4f::new_perspective(
            film.aspect_ratio,
            config.fov.to_radians(),
            z_near,
            z_far,
        ));

        // After projecting into clip space we rescale the image space between 0 and 1 and make sure
        // the top left corner of the image space corresponds to (0,0) and the bottom right to (1,1)
        let to_ndc = Transform3f::from_matrix_unchecked(
            Matrix4f::new_nonuniform_scaling(&Vector3f::new(0.5, -0.5, 1.0))
                * Matrix4f::new_translation(&Vector3f::new(1.0, -1.0, 0.0)),
        );

        /* Applies a perspective projection followed by a translation and
        scaling factor to land in normalized device coordinates (NDC) between 0 and 1. */
        let camera_to_sample = to_ndc * perspective;
        let sample_to_camera = camera_to_sample.inverse();

        Perspective {
            film: Arc::new(film),
            camera_to_world: config.to_world.into(),
            sample_to_camera,
            camera_to_sample,
        }
    }
}

impl SensorPlugin for Perspective {
    /// Samples a ray for a sample position on the normalized image plane
    fn sample_ray(&self, sample_pos: Point2f, _sampler: &mut Sampler) -> Ray {
        let near_p = self.sample_to_camera * Point3f::new(sample_pos.x, sample_pos.y, 0.0);

        // Create a new ray at passing through the near_p point on the plane
        // and transform it to world coordinate
        Ray::new(
            self.camera_to_world * Point3f::new(0.0, 0.0, 0.0),
            self.camera_to_world * near_p.coords.normalize(),
            0.0,
        )
    }

    fn film(&self) -> Arc<Film> {
        self.film.clone()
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
