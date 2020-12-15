use super::{BsdfPlugin, BsdfRecord};
use crate::textures::ConstantTextureConfig;
use crate::textures::TextureConfig;
use crate::utils::parsing::from_texture_or_array;
use crate::{
    gen_struct_config,
    textures::{ConstantTexture, Texture, TexturePlugin},
    utils::{vector::*, warp, Float, INV_PI},
};
use nalgebra::ArrayStorage;
use serde::de::value::MapAccessDeserializer;
use serde::de::MapAccess;
use serde::de::SeqAccess;
use serde::de::Visitor;
use serde::Deserialize;
use serde::Deserializer;
use std::fmt::Display;
use std::marker::PhantomData;

/// A lambertian diffuse BSDF with a given reflectance albedo
/// If created with a color sets a constant texture
#[derive(Debug)]
pub struct Diffuse {
    albedo: Texture,
}

gen_struct_config!(DiffuseConfig, {
    albedo: TextureConfig = TextureConfig::Constant(ConstantTextureConfig::default()) => "from_texture_or_array"
});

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
    // fn scatter(&self, ray: &Ray, its: &ItsRecord, sample: Vector2f) -> (Option<Ray>, Color3f) {
    //     let n = its.sh_frame.n;
    //     let scatter_direction = n + warp::square_to_random_unit_vector(sample);
    //     let scattered = Ray::new(its.p, scatter_direction, ray.time);
    //     (Some(scattered), self.albedo.eval(its.uv, its.p))
    // }

    /// Sample a lambertian bsdf (eval / pdf * cos(theta))
    fn sample(&self, bsdf_rec: &mut BsdfRecord, sample: Vector2f) -> Color3f {
        bsdf_rec.wo = Some(warp::square_to_cosine_hemisphere(sample));
        self.albedo.eval(bsdf_rec.its.uv, bsdf_rec.its.pos)
    }

    fn sample_and_pdf(&self, bsdf_rec: &mut BsdfRecord, sample: Vector2f) -> (Color3f, Float) {
        bsdf_rec.wo = Some(warp::square_to_cosine_hemisphere(sample));
        (
            self.albedo.eval(bsdf_rec.its.uv, bsdf_rec.its.pos),
            warp::square_to_cosine_hemisphere_pdf(&bsdf_rec.wo.unwrap()),
        )
    }

    fn eval(&self, bsdf_rec: &BsdfRecord) -> Color3f {
        self.albedo.eval(bsdf_rec.its.uv, bsdf_rec.its.pos) * INV_PI
    }

    fn pdf(&self, bsdf_rec: &BsdfRecord) -> Float {
        // We importance sample the lambertian bsdf with a cosine weighted hemisphere pdf
        if let Some(wo) = &bsdf_rec.wo {
            warp::square_to_cosine_hemisphere_pdf(wo)
        } else {
            panic!("Cannot evaluate pdf for the unkown outgoing direction")
        }
    }
}

/// Printing Diffuse
impl Display for Diffuse {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "Diffuse [ albedo = {} ]", self.albedo)
    }
}
