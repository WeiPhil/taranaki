use super::BsdfPlugin;
use crate::{
    core::{
        ray::Ray,
        shapes::ItsRecord,
        textures::{ConstantTexture, Texture, TexturePlugin},
    },
    utils::{vector::*, warp},
};
use std::fmt::Display;

/// A lambertian diffuse BSDF with a given reflectance albedo
/// If created with a color sets a constant texture
#[derive(Debug)]
pub struct Diffuse {
    albedo: Texture,
}

impl Diffuse {
    /// Create a new diffuse BSDF with the given albedo
    pub fn new(albedo: Color3f) -> Diffuse {
        Diffuse {
            albedo: Texture::Constant(ConstantTexture::new(albedo)),
        }
    }

    pub fn from_texture(texture: Texture) -> Diffuse {
        Diffuse { albedo: texture }
    }
}

impl BsdfPlugin for Diffuse {
    /// A simple labertian surface
    fn scatter(&self, ray: &Ray, rec: &ItsRecord, sample: Point2f) -> (Option<Ray>, Color3f) {
        let n = rec.sh_frame.n();
        let scatter_direction = n + warp::square_to_random_unit_vector(sample);
        let scattered = Ray::new(rec.p, scatter_direction, ray.time());
        (Some(scattered), self.albedo.eval(rec.uv, rec.p))
    }
}

/// Printing Diffuse
impl Display for Diffuse {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "Diffuse [ albedo = {} ]", self.albedo)
    }
}
