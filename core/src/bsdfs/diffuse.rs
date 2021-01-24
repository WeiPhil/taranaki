use super::{BsdfPlugin, BsdfRecord};
use crate::utils::parsing::from_texture_or_array;
use crate::{
    gen_struct_config,
    records::BsdfComponent,
    textures::{Texture, TexturePlugin},
    utils::{vector::*, warp, Float, INV_PI},
};
use crate::{textures::TextureConfig, utils::frame::Frame};
use core::fmt::Debug;

/// A lambertian diffuse BSDF with a given reflectance albedo
/// If created with a color sets a constant texture
pub struct Diffuse {
    albedo: Texture,
}

gen_struct_config!(DiffuseConfig for Diffuse, {
    #[serde(deserialize_with = "from_texture_or_array")]
    albedo: TextureConfig where "default_albedo" = TextureConfig::from(Color3f::new(0.5,0.5,0.5))
});

impl Diffuse {
    /// Create a new diffuse BSDF with the given albedo
    pub fn new(config: DiffuseConfig) -> Diffuse {
        Diffuse {
            albedo: config.albedo.into(),
        }
    }
}

impl BsdfPlugin for Diffuse {
    fn sample(&self, bsdf_rec: &mut BsdfRecord, sample: Vector2f) -> Color3f {
        // Check that we are on the correct side of the hemisphere
        if Frame::cos_theta(&bsdf_rec.wi) <= 0.0 {
            return Color3f::zeros();
        }
        bsdf_rec.wo = Some(warp::square_to_cosine_hemisphere(sample));
        bsdf_rec.sampled_component = BsdfComponent::DIFFUSE_REFLECTION;
        bsdf_rec.eta = 1.0;
        self.albedo.eval(bsdf_rec.its.uv)
    }

    fn eval(&self, bsdf_rec: &BsdfRecord) -> Color3f {
        if let Some(wo) = &bsdf_rec.wo {
            // Check that we are on the correct side of the hemisphere
            if Frame::cos_theta(&bsdf_rec.wi) <= 0.0 || Frame::cos_theta(&wo) <= 0.0 {
                return Color3f::zeros();
            }
            self.albedo.eval(bsdf_rec.its.uv) * INV_PI * Frame::cos_theta(wo)
        } else {
            panic!("Cannot evaluate the material for an unkown outgoing direction")
        }
    }

    /// Returns the pdf of sampling that BRDF
    fn pdf(&self, bsdf_rec: &BsdfRecord) -> Float {
        // We importance sample the lambertian bsdf with a cosine weighted hemisphere pdf
        if let Some(wo) = &bsdf_rec.wo {
            if Frame::cos_theta(&bsdf_rec.wi) <= 0.0 || Frame::cos_theta(&wo) <= 0.0 {
                return 0.0;
            }
            warp::square_to_cosine_hemisphere_pdf(wo)
        } else {
            panic!("Cannot evaluate the pdf for an unkown outgoing direction")
        }
    }

    fn sample_and_pdf(&self, bsdf_rec: &mut BsdfRecord, sample: Vector2f) -> (Color3f, Float) {
        // Check that we are on the correct side of the hemisphere
        if Frame::cos_theta(&bsdf_rec.wi) <= 0.0 {
            return (Color3f::zeros(), 0.0);
        }
        bsdf_rec.wo = Some(warp::square_to_cosine_hemisphere(sample));
        bsdf_rec.sampled_component = BsdfComponent::DIFFUSE_REFLECTION;
        (
            self.albedo.eval(bsdf_rec.its.uv),
            warp::square_to_cosine_hemisphere_pdf(&bsdf_rec.wo.unwrap()),
        )
    }

    fn components(&self) -> BsdfComponent {
        BsdfComponent::DIFFUSE_REFLECTION
    }
}

impl Debug for Diffuse {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "Diffuse [ albedo = {:?} ]", self.albedo)
    }
}
