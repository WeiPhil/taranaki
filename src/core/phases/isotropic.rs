use crate::{
    core::{
        bsdfs::BsdfPlugin,
        hittable::HitRecord,
        ray::Ray,
        textures::{ConstantTexture, Texture, TexturePlugin},
    },
    utils::{vector::*, warp},
};
use std::fmt::Display;

/// A lambertian diffuse BSDF with a given reflectance albedo
/// If created with a color sets a constant texture
#[derive(Debug)]
pub struct Isotropic {
    albedo: Texture,
}

impl Isotropic {
    /// Create a new diffuse BSDF with the given albedo
    pub fn new(albedo: Color3f) -> Isotropic {
        Isotropic {
            albedo: Texture::Constant(ConstantTexture::new(albedo)),
        }
    }

    pub fn from_texture(texture: Texture) -> Isotropic {
        Isotropic { albedo: texture }
    }
}

impl BsdfPlugin for Isotropic {
    /// A simple isotropic phase function
    fn scatter(&self, ray: &Ray, rec: &HitRecord, sample: Point2f) -> (Option<Ray>, Color3f) {
        let scattered = Ray::new(rec.p, warp::square_to_uniform_sphere(sample), ray.time());
        (Some(scattered), self.albedo.eval(rec.uv, rec.p))
    }
}

/// Printing  Isotropic
impl Display for Isotropic {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, " Isotropic [ albedo = {} ]", self.albedo)
    }
}
