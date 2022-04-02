use na::UniformNorm;

use crate::base::{vector::*, ScalarFloat};
use std::fmt::Debug;

/// Epsilon to not self-intersect the geometry at the origin
#[cfg(not(feature = "double_precision"))]
pub const RAY_EPSILON: ScalarFloat = 1e-4;
#[cfg(feature = "double_precision")]
pub const RAY_EPSILON: ScalarFloat = 1e-7;
/// Epsilon to not intersect the geometry for which we are testing visibility
#[cfg(not(feature = "double_precision"))]
pub const SHADOW_RAY_EPSILON: ScalarFloat = 1e-3;
#[cfg(feature = "double_precision")]
pub const SHADOW_RAY_EPSILON: ScalarFloat = 1e-5;

#[cfg(feature = "spectral")]
use crate::base::spectrum::{SampledWavelengths, SpectralPdf};

#[derive(Clone, Debug)]
/// A Ray structure that is used for ray-tracing the scene.
/// The ray also stores time (e.g. for motion blur) and
/// the wavelengths associated with the ray in spectral mode.
pub struct Ray {
    /// Ray origin
    pub origin: Point3fs,
    /// Ray direction in world coordinates.
    pub dir: Vector3fs,
    /// Ray reciprocal direction
    pub inv_dir: Vector3fs,
    /// Minimum position along the ray
    pub min_t: ScalarFloat,
    /// Maximum position along the ray
    pub max_t: ScalarFloat,
    /// Ray time
    pub time: ScalarFloat,
    #[cfg(feature = "spectral")]
    /// Wavelengths associated with the sampled ray
    pub wavelengths: SampledWavelengths,
    #[cfg(feature = "spectral")]
    /// Probability of the selected wavelength to be sampled
    pub wavelength_pdf: SpectralPdf,
}

#[derive(Clone)]
/// Shadow rays are only used to check occlusion in the scene and
/// do not carry any additional information such as time or wavelength
pub struct ShadowRay {
    /// Ray origin
    pub origin: Point3fs,
    /// Ray direction
    pub dir: Vector3fs,
    /// Ray reciprocal direction
    pub inv_dir: Vector3fs,
    /// Minimum position along the ray
    pub min_t: ScalarFloat,
    /// Maximum position along the ray
    pub max_t: ScalarFloat,
}

impl From<Ray> for ShadowRay {
    fn from(ray: Ray) -> Self {
        ShadowRay {
            origin: ray.origin,
            dir: ray.dir,
            inv_dir: ray.inv_dir,
            min_t: ray.min_t,
            max_t: ray.max_t,
        }
    }
}

impl Ray {
    /// Creates a new ray with default minimum and maximum t
    #[cfg(not(feature = "spectral"))]
    pub fn new(origin: Point3fs, dir: Vector3fs, time: ScalarFloat) -> Ray {
        // In large scenes, the epsilon needs to be scaled to avoid self-intersections or so-called (shadow-acne)
        Ray {
            origin,
            dir,
            inv_dir: Vector3fs::new(1.0 / dir.x, 1.0 / dir.y, 1.0 / dir.z),
            time,
            min_t: RAY_EPSILON * (1.0 + origin.coords.apply_norm(&UniformNorm)),
            max_t: ScalarFloat::MAX,
        }
    }

    /// Creates a new ray with default minimum and maximum t as well as the sampled wavelengths
    #[cfg(feature = "spectral")]
    pub fn new(
        origin: Point3fs,
        dir: Vector3fs,
        time: ScalarFloat,
        wavelengths: SampledWavelengths,
        wavelength_pdf: SpectralPdf,
    ) -> Ray {
        // In large scenes, the epsilon needs to be scaled to avoid self-intersections or so-called (shadow-acne)
        Ray {
            origin,
            dir,
            inv_dir: Vector3fs::new(1.0 / dir.x, 1.0 / dir.y, 1.0 / dir.z),
            time,
            min_t: RAY_EPSILON * (1.0 + origin.coords.apply_norm(&UniformNorm)),
            max_t: ScalarFloat::MAX,
            wavelengths,
            wavelength_pdf,
        }
    }

    /// Evalute the ray at position t as ray.origin + t * ray.dir
    pub fn at(&self, t: ScalarFloat) -> Point3fs {
        self.origin + t * self.dir
    }

    /// Update the position, the direction and the reciprocal of the direction
    pub fn update_with(&mut self, origin: Point3fs, dir: Vector3fs, rescale_min_t: bool) {
        self.origin = origin;
        // In large scenes, the epsilon needs to be scaled to avoid significant self-intersections or so-called (shadow-acne)
        self.dir = dir;
        self.inv_dir = Vector3fs::new(1.0 / dir.x, 1.0 / dir.y, 1.0 / dir.z);
        // We only rescale the minimum t if it is smaller
        if rescale_min_t {
            self.min_t = RAY_EPSILON * (1.0 + origin.coords.apply_norm(&UniformNorm))
        }
    }
}

impl ShadowRay {
    /**
     *  Creates a new shadow ray given the desired unocluded distance.
     *  The ray also accounts for the scene's size setting appropriate minimum and maximum t.
     */
    pub fn new(origin: Point3fs, dir: Vector3fs, dist: ScalarFloat) -> ShadowRay {
        // In large scenes, the epsilon needs to be scaled to avoid significant self-intersections or so-called (shadow-acne)
        ShadowRay {
            origin,
            dir,
            inv_dir: Vector3fs::new(1.0 / dir.x, 1.0 / dir.y, 1.0 / dir.z),
            min_t: RAY_EPSILON * (1.0 + origin.coords.apply_norm(&UniformNorm)),
            max_t: dist * (1.0 - SHADOW_RAY_EPSILON),
        }
    }

    /// Evalute the ray's position at t
    pub fn at(&self, t: ScalarFloat) -> Point3fs {
        self.origin + t * self.dir
    }

    /// Update the position, the direction and the reciprocal of the direction
    pub fn update_with(&mut self, origin: Point3fs, dir: Vector3fs, rescale_min_t: bool) {
        self.origin = origin;
        // In large scenes, the epsilon needs to be scaled to avoid significant self-intersections or so-called (shadow-acne)
        self.dir = dir;
        self.inv_dir = Vector3f::new(1.0 / dir.x, 1.0 / dir.y, 1.0 / dir.z);
        // We only rescale the minimum t if it is smaller
        if rescale_min_t {
            self.min_t = RAY_EPSILON * (1.0 + origin.coords.apply_norm(&UniformNorm))
        }
    }
}

#[test]
#[cfg(not(feature = "spectral"))]
fn at_test() {
    use approx::abs_diff_eq;

    let ray = Ray::new(
        Point3f::new(0.0, 0.0, -1.0),
        Vector3f::new(0.0, 0.0, -1.0),
        0.0,
    );

    assert!(abs_diff_eq!(
        ray.at(2.0).coords,
        Vector3f::new(0.0, 0.0, -3.0)
    ));
}
