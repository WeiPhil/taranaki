use super::ray::Ray;
use super::*;

pub struct Camera {
    origin: Point3f,
    horizontal: Vector3f,
    vertical: Vector3f,
    lower_left_corner: Point3f,
}

impl Camera {
    pub fn new() -> Camera {
        Camera {
            origin: Point3f::from(&[0.0, 0.0, 0.0]),
            horizontal: Vector3f::from(&[4.0, 0.0, 0.0]),
            vertical: Vector3f::from(&[0.0, 2.25, 0.0]),
            lower_left_corner: Vector3f::from(&[-2.0, -1.125, -1.0]),
        }
    }

    pub fn get_ray(&self, u: Float, v: Float) -> Ray {
        Ray::new(
            self.origin.clone(),
            &self.lower_left_corner + u * &self.horizontal + v * &self.vertical,
        )
    }
}
