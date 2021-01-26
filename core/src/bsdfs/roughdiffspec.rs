use super::{BsdfPlugin, BsdfRecord};

use crate::{
    gen_struct_config,
    records::BsdfComponent,
    utils::{
        common::fresnel,
        frame::Frame,
        microfacet::{BeckmannDistribtion, MicrofacetDistribution},
        parsing::from_array2f_or_float,
        vector::*,
        warp, Float, INV_PI,
    },
};
use std::fmt::Debug;
pub struct RoughDiffSpec {
    /// The relative index of refraction
    eta: Float,
    /// Inverse of the relative index of refraction
    inv_eta: Float,
    /// Roughness of the material (alpha_x, alpha_y)
    _alpha: Vector2f,
    /// Microfacet distribution
    micro_dist: BeckmannDistribtion,
    /// Albedo of the diffuse component
    kd: Color3f,
    /// Specular normalization factor for energy conservation
    ks: Float,
}

gen_struct_config!(RoughDiffSpecConfig for RoughDiffSpec, {
    #[serde(deserialize_with = "from_array2f_or_float")]
    alpha: Vector2f where "default_alpha" = Vector2f::new(0.1,0.1),
    /// Interior medium index of refraction, default = air
    ext_ior : Float where "default_ext_ior" = 1.000277 ,
    /// Extorior medium index of refraction, default = BK7 borosilicate optical glass
    int_ior : Float where "default_int_ior" = 1.5046 ,
    /// Albedo of the diffuse component
    kd : Color3f where "default_kd" = Color3f::new(0.5,0.5,0.5),
});

impl RoughDiffSpec {
    pub fn new(config: RoughDiffSpecConfig) -> RoughDiffSpec {
        let eta = config.int_ior / config.ext_ior;
        let alpha = config.alpha;
        RoughDiffSpec {
            eta,
            inv_eta: 1.0 / eta,
            micro_dist: BeckmannDistribtion::new(alpha.x, alpha.y),
            _alpha: alpha,
            kd: config.kd,
            ks: 1.0 - config.kd.max(),
        }
    }
}

// TODO : Add naive sampling strategies
impl BsdfPlugin for RoughDiffSpec {
    fn sample(&self, bsdf_rec: &mut BsdfRecord, sample: Vector2f) -> Color3f {
        // If the incident direction is not in the right hemisphere
        if Frame::cos_theta(&bsdf_rec.wi) <= 0.0 {
            return Color3f::zeros();
        }

        /* Relative index of refraction */
        bsdf_rec.eta = 1.0;

        let mut sample = sample;

        let cos_theta_wo;
        if sample.x < self.ks {
            // specular case
            sample.x = sample.x / self.ks;

            // Sample the distribution of visible microfacet normal
            let m = self.micro_dist.sample(&bsdf_rec.wi, sample);

            // Reflected incident direction about wh
            bsdf_rec.wo = Some(2.0 * (m.dot(&bsdf_rec.wi)) * m - bsdf_rec.wi);
            bsdf_rec.sampled_component = BsdfComponent::GLOSSY_REFLECTION;

            cos_theta_wo = Frame::cos_theta(&bsdf_rec.wo.unwrap());
            if cos_theta_wo <= 0.0 {
                return Color3f::new(0.0, 0.0, 0.0);
            }

            let (_, fr) = fresnel(Frame::cos_theta(&bsdf_rec.wi), self.eta, self.inv_eta);

            self.kd * fr * self.micro_dist.smith_g1(&bsdf_rec.wo.unwrap(), &m) / self.ks
        } else {
            // diffuse case
            sample.x = (sample.x - self.ks) / (1.0 - self.ks);

            bsdf_rec.wo = Some(warp::square_to_cosine_hemisphere(sample));
            bsdf_rec.sampled_component = BsdfComponent::DIFFUSE_REFLECTION;

            self.kd / (1.0 - self.ks)
        }
    }

    fn eval(&self, bsdf_rec: &BsdfRecord) -> Color3f {
        if let Some(wo) = &bsdf_rec.wo {
            let cos_theta_i = Frame::cos_theta(&bsdf_rec.wi);

            // Check that we are on the correct side of the hemisphere
            if cos_theta_i <= 0.0 || Frame::cos_theta(&wo) <= 0.0 {
                return Color3f::zeros();
            }

            // Compute half-vector
            let wh = (bsdf_rec.wi + wo).normalize();

            let d = self.micro_dist.eval(&wh);

            if d == 0.0 {
                Color3f::zeros();
            }
            let g = self.micro_dist.shadow_masking(&bsdf_rec.wi, &wo, &wh);
            let (_, f) = fresnel(bsdf_rec.wi.dot(&wh), self.eta, self.inv_eta);

            // Note that the cos_theta(wo) factor cancels out for the microfacet component
            self.kd * INV_PI * Frame::cos_theta(&wo)
                + Color3f::repeat((1.0 - self.ks) * (f * g * d) / (4.0 * cos_theta_i))
        } else {
            panic!("Cannot evaluate the material for an unkown outgoing direction")
        }
    }

    // TODO: test correctness
    fn pdf(&self, bsdf_rec: &BsdfRecord) -> Float {
        if let Some(wo) = &bsdf_rec.wo {
            if Frame::cos_theta(&bsdf_rec.wi) <= 0.0 || Frame::cos_theta(&wo) <= 0.0 {
                return 0.0;
            }
            let m = (bsdf_rec.wi + wo).normalize();

            // Jacobian factor of the half-vector mapping (See Walter et. al ,2007)
            let jh = 1.0 / (4.0 * (m.dot(&bsdf_rec.wi)));

            self.ks * self.micro_dist.pdf(&bsdf_rec.wi, &m) * jh
                + (1.0 - self.ks) * warp::square_to_cosine_hemisphere_pdf(&wo)
        } else {
            panic!("Cannot evaluate the material for an unkown outgoing direction")
        }
    }

    fn sample_and_pdf(&self, bsdf_rec: &mut BsdfRecord, sample: Vector2f) -> (Color3f, Float) {
        let sample = self.sample(bsdf_rec, sample);
        let pdf = self.pdf(bsdf_rec);
        (sample, pdf)
    }

    fn components(&self) -> BsdfComponent {
        BsdfComponent::GLOSSY_REFLECTION
    }
}

impl Debug for RoughDiffSpec {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "RoughDiffSpec []",)
    }
}
