use super::{BsdfPlugin, BsdfRecord};

use crate::{
    gen_struct_config,
    records::BsdfComponent,
    utils::{
        common::reflect,
        frame::Frame,
        microfacet::{BeckmannDistribtion, MicrofacetDistribution},
        vector::*,
        warp, Float,
    },
};
use std::fmt::Debug;
pub struct RoughDiffSpec {
    /// The relative index of refraction
    eta: Float,
    /// Roughness in x
    alpha_x: Float,
    /// Roughness in y
    alpha_y: Float,
    /// Microfacet distribution
    micro_dist: BeckmannDistribtion,
    /// Albedo of the diffuse component
    kd: Color3f,
    /// Specular normalization factor for energy conservation
    ks: Float,
}

gen_struct_config!(RoughDiffSpecConfig for RoughDiffSpec, {
    alpha_x: Float where "default_alpha_x" = 0.1,
    alpha_y: Float where "default_alpha_y" = 0.1,
    /// Interior medium index of refraction, default = air
    ext_ior : Float where "default_ext_ior" = 1.000277 ,
    /// Extorior medium index of refraction, default = BK7 borosilicate optical glass
    int_ior : Float where "default_int_ior" = 1.5046 ,
    /// Albedo of the diffuse component
    kd : Color3f where "default_kd" = Color3f::new(0.5,0.5,0.5),
});

impl RoughDiffSpec {
    pub fn new(config: RoughDiffSpecConfig) -> RoughDiffSpec {
        RoughDiffSpec {
            eta: config.int_ior / config.ext_ior,
            alpha_x: config.alpha_x,
            alpha_y: config.alpha_y,
            micro_dist: BeckmannDistribtion::new(config.alpha_x, config.alpha_y),
            kd: config.kd,
            ks: 1.0 - config.kd.max(),
        }
    }
}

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
        if sample.x < self.ks || true {
            // specular case
            sample.x = sample.x / self.ks;

            // Sample the microfacet normal
            let m = self.micro_dist.sample_visible(&bsdf_rec.wi, sample);

            // Reflected incident direction about wh
            bsdf_rec.wo = Some(2.0 * (m.dot(&bsdf_rec.wi)) * m - bsdf_rec.wi);

            cos_theta_wo = Frame::cos_theta(&bsdf_rec.wo.unwrap());
            if cos_theta_wo <= 0.0 {
                return Color3f::new(0.0, 0.0, 0.0);
            }

            let jh = 1.0 / (4.0 * (m.dot(&bsdf_rec.wo.unwrap())));

            let pdf = self.micro_dist.eval(&m) * self.micro_dist.smith_g1(&bsdf_rec.wi, &m)
                / (4.0 * Frame::cos_theta(&bsdf_rec.wi));

            // self.micro_dist.pdf_visible(&bsdf_rec.wi, &m)

            self.kd * cos_theta_wo / (self.micro_dist.pdf_visible(&bsdf_rec.wi, &m) * jh)
        } else {
            // diffuse case
            sample.x = (sample.x - self.ks) / (1.0 - self.ks);

            bsdf_rec.wo = Some(warp::square_to_cosine_hemisphere(sample));

            cos_theta_wo = Frame::cos_theta(&bsdf_rec.wo.unwrap());

            self.kd * cos_theta_wo / (warp::square_to_cosine_hemisphere_pdf(&bsdf_rec.wo.unwrap()))
        }
    }

    fn eval(&self, _bsdf_rec: &BsdfRecord) -> Color3f {
        //             /* Calculate all the angles, the Beckmann Distribution,
        //  * the Fresnel, everything needed to evaluate the microfacet distribution.
        //  */
        // let wh = (bRec.wi + bRec.wo).normalized();
        // let cosThetaI = Frame::cosTheta(bRec.wi);
        // let cosThetaO = Frame::cosTheta(bRec.wo);
        // let cosThetaH = Frame::cosTheta(wh);
        // // Handling extreme cases
        // if (cosThetaI <= 0.0f || cosThetaO <= 0.0f || cosThetaH <= 0.0f ||
        //     bRec.measure != ESolidAngle)
        //   return Color3f(0.0f);

        // // We update the needed change because of textures
        // Color3f texColor = m_kd;
        // bRec.alpha = getRoughness(bRec);
        // if (hasTexture())
        //   texColor = handleTextures(bRec, false);

        // float D = Warp::squareToBeckmannPdf(wh, bRec.alpha);
        // float Gwiwh = G1(bRec.wi, wh, bRec.alpha);
        // float Gwowh = G1(bRec.wo, wh, bRec.alpha);
        // float F = fresnel(wh.dot(bRec.wi), m_extIOR, m_intIOR);

        // return texColor * INV_PI +
        //        m_ks * ((D * F * Gwiwh * Gwowh) /
        //                (4.0f * cosThetaI * cosThetaO * cosThetaH));

        todo!()
    }

    fn pdf(&self, bsdf_rec: &BsdfRecord) -> Float {
        let wo = bsdf_rec.wo.unwrap();

        // average pdf between diffuse and specular part
        if Frame::cos_theta(&bsdf_rec.wi) <= 0.0 || Frame::cos_theta(&wo) <= 0.0 {
            return 0.0;
        }
        let m = (bsdf_rec.wi + wo).normalize();

        // The jacobian factor of the beckmann density
        let jh = 1.0 / (4.0 * (m.dot(&wo)));

        // let micro_pdf = self.micro_dist.eval(&m) * self.micro_dist.smith_g1(&bsdf_rec.wi, &m)
        //     / (4.0 * Frame::cos_theta(&bsdf_rec.wi));

        self.ks * self.micro_dist.pdf_visible(&bsdf_rec.wi, &m) * jh
            + (1.0 - self.ks) * warp::square_to_cosine_hemisphere_pdf(&wo)
    }

    fn sample_and_pdf(&self, bsdf_rec: &mut BsdfRecord, sample: Vector2f) -> (Color3f, Float) {
        todo!()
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
