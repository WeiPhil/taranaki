use crate::{
    core::{
        bsdfs::{BsdfPlugin, BsdfRecord},
        textures::{ConstantTexture, Texture, TexturePlugin},
    },
    utils::{vector::*, warp, Float},
};
use std::fmt::Display;

/// A simple isotropic phase function with a given albedo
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
    fn sample(&self, bsdf_rec: &mut BsdfRecord, sample: Point2f) -> Color3f {
        bsdf_rec.wo = warp::square_to_uniform_sphere(sample);
        self.albedo.eval(bsdf_rec.its.uv, bsdf_rec.its.p)
    }

    fn sample_and_pdf(&self, _bsdf_rec: &mut BsdfRecord, _sample: Point2f) -> (Color3f, Float) {
        todo!()
    }

    fn eval(&self, _bsdf_rec: &BsdfRecord) -> Color3f {
        todo!()
    }

    fn pdf(&self, _bsdf_rec: &BsdfRecord) -> Float {
        todo!()
    }
}

/// Printing  Isotropic
impl Display for Isotropic {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, " Isotropic [ albedo = {} ]", self.albedo)
    }
}
