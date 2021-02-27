use crate::{
    base::configparsing::variants::texture_or_reflectance_spectrum,
    base::records::{BsdfLobe, BsdfRecord},
    base::spectrum::{rgb::RgbSpectrumConfig, Spectrum},
    base::{vector::*, warp, Float},
    bsdfs::BsdfPlugin,
    gen_struct_config,
    textures::*,
};
use std::fmt::Debug;

/// A simple isotropic phase function with a given albedo
/// If created with a color sets a constant texture
pub struct Isotropic {
    albedo: Texture,
}

gen_struct_config!(IsotropicConfig for Isotropic, {
    #[serde(deserialize_with = "texture_or_reflectance_spectrum")]
    albedo: TextureConfig where "default_albedo" = TextureConfig::from(RgbSpectrumConfig::Reflectance{ rgb : Color3f::repeat(0.5)})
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
    fn sample(&self, bsdf_rec: &mut BsdfRecord, sample: Vector2f) -> Spectrum {
        bsdf_rec.wo = Some(warp::square_to_uniform_sphere(sample));
        self.albedo.eval(&bsdf_rec.its)
    }

    fn eval(&self, _bsdf_rec: &BsdfRecord) -> Spectrum {
        todo!()
    }

    fn pdf(&self, _bsdf_rec: &BsdfRecord) -> Float {
        todo!()
    }

    fn sample_and_pdf(&self, _bsdf_rec: &mut BsdfRecord, _sample: Vector2f) -> (Spectrum, Float) {
        todo!()
    }

    fn lobes(&self) -> BsdfLobe {
        todo!()
    }
}

impl Debug for Isotropic {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, " Isotropic [ albedo = {:?} ]", self.albedo)
    }
}
