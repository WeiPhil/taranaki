use crate::{
    bsdfs::{BsdfPlugin, BsdfRecord},
    gen_struct_config,
    textures::*,
    utils::{vector::*, warp, Float},
};
use std::fmt::Display;

/// A simple isotropic phase function with a given albedo
/// If created with a color sets a constant texture
#[derive(Debug)]
pub struct Isotropic {
    albedo: Texture,
}

gen_struct_config!(IsotropicConfig for Isotropic, {
    albedo: TextureConfig where "default_albedo" = TextureConfig::from(Color3f::new(0.0,0.0,0.0))
});

impl Isotropic {
    /// Create a new diffuse BSDF with the given albedo
    pub fn new(config: IsotropicConfig) -> Isotropic {
        Isotropic {
            albedo: config.albedo.into(),
        }
    }

    pub fn from_texture(texture: Texture) -> Isotropic {
        Isotropic { albedo: texture }
    }
}

impl BsdfPlugin for Isotropic {
    fn sample(&self, bsdf_rec: &mut BsdfRecord, sample: Vector2f) -> Color3f {
        bsdf_rec.wo = Some(warp::square_to_uniform_sphere(sample));
        self.albedo.eval(bsdf_rec.its.uv, bsdf_rec.its.pos)
    }

    fn sample_and_pdf(&self, _bsdf_rec: &mut BsdfRecord, _sample: Vector2f) -> (Color3f, Float) {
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
