use super::{Bsdf, BsdfConfig, BsdfPlugin, DiffuseConfig};

use crate::{
    base::records::{BsdfComponent, BsdfRecord},
    base::{
        color,
        frame::Frame,
        records::ItsRecord,
        transform::{Transform2, Transform2Config},
        vector::*,
        Float,
    },
    gen_struct_config,
    textures::{CheckerboardTextureConfig, Texture, TextureConfig, TexturePlugin},
};
use num_traits::Zero;
use std::{fmt::Debug, sync::Arc};

/// The bumpmap bsdf does no
pub struct BumpMap {
    /// The underlying texture used for displacement
    texture: Texture,
    /// An optional transform to apply to the uv coordinates
    transform: Transform2,
    /// The nested bsdf that will be evaluated
    bsdf: Arc<Bsdf>,
    /// The displacement delta used TODO: use screen-space displacement
    epsilon: Float,
    /// The inverse of the displacement delta used TODO: use screen-space displacement
    inv_epsilon: Float,
    /// An optional scaling, usually to compensate the loss in energy
    scale: Float,
}

gen_struct_config!(BumpMapConfig for BumpMap, {
    texture: TextureConfig where "default_texture" = TextureConfig::from(CheckerboardTextureConfig::default()),
    bsdf: Box<BsdfConfig> where "default_bsdf" = Box::new(BsdfConfig::from(DiffuseConfig::default())),
    transform: Transform2Config where "default_transform" = Transform2Config::default(),
    epsilon: Float where "default_epsilon" = 1e-4,
    scale: Float where "default_scale" = 1.0,
});

impl BumpMap {
    /// Create a new constant texture with the given color
    pub fn new(config: BumpMapConfig) -> BumpMap {
        BumpMap {
            texture: config.texture.into(),
            bsdf: Arc::new(Bsdf::from(*config.bsdf)),
            transform: config.transform.into(),
            epsilon: config.epsilon,
            inv_epsilon: 1.0 / config.epsilon,
            scale: config.scale,
        }
    }

    /// Computes the new displaced frame that will be used for the underlying bsdf
    /// evaluation.
    pub fn displaced_frame(&self, its: &ItsRecord) -> Frame {
        // Evaluate the texture at the required deltas
        let eval = color::rgb_to_lum(&self.texture.eval(&its.uv));
        let eval_du = color::rgb_to_lum(
            &self
                .texture
                .eval(&Point2f::new(its.uv.x + self.epsilon, its.uv.y)),
        );
        let eval_dv = color::rgb_to_lum(
            &self
                .texture
                .eval(&Point2f::new(its.uv.x, its.uv.y + self.epsilon)),
        );

        let grad_du = (eval_du - eval) * self.inv_epsilon;
        let grad_dv = (eval_dv - eval) * self.inv_epsilon;

        // We ignore the dndu and dndv terms for now. TODO: add it
        let dpdu = (its.dpdu + grad_du * its.sh_frame.n).normalize();
        let dpdv = (its.dpdv + grad_dv * its.sh_frame.n).normalize();
        let mut n = dpdu.cross(&dpdv);

        // While not the most accurate to prevent the "shadow-terminator" effect
        // Flipping the normal
        if its.geo_frame.n.dot(&n) < 0.0 {
            n = -n;
        }

        Frame::from_n_dpdu(n, dpdu)
    }
}

impl BsdfPlugin for BumpMap {
    fn sample(&self, bsdf_rec: &mut BsdfRecord, sample: Vector2f) -> Color3f {
        let mut displaced_its = bsdf_rec.its.clone();
        displaced_its.sh_frame = self.displaced_frame(bsdf_rec.its);
        displaced_its.wi = displaced_its.to_local(&bsdf_rec.its.to_world(&bsdf_rec.wi));
        let mut displaced_bsdf_rec = BsdfRecord::from_its(&displaced_its);

        let sampled = self.bsdf.sample(&mut displaced_bsdf_rec, sample);

        if !sampled.is_zero() {
            let displaced_wo = displaced_bsdf_rec.wo.unwrap();
            bsdf_rec.sampled_component = displaced_bsdf_rec.sampled_component;
            bsdf_rec.wo = Some(
                bsdf_rec
                    .its
                    .to_local(&displaced_its.to_world(&displaced_wo)),
            );
            bsdf_rec.eta = displaced_bsdf_rec.eta;

            if Frame::cos_theta(&bsdf_rec.wo.unwrap()) * Frame::cos_theta(&displaced_wo) <= 0.0 {
                Color3f::zeros()
            } else {
                sampled * self.scale
            }
        } else {
            Color3f::zeros()
        }
    }

    fn eval(&self, bsdf_rec: &BsdfRecord) -> Color3f {
        let mut displaced_its = bsdf_rec.its.clone();
        // Set displaced frame
        displaced_its.sh_frame = self.displaced_frame(bsdf_rec.its);

        // Transform local directions
        let displaced_wo = displaced_its.to_local(&bsdf_rec.its.to_world(&bsdf_rec.wo.unwrap()));
        displaced_its.wi = displaced_its.to_local(&bsdf_rec.its.to_world(&bsdf_rec.wi));

        // Create a new displaced query
        let mut displaced_bsdf_rec = BsdfRecord::from_its(&displaced_its).with_wo(displaced_wo);
        displaced_bsdf_rec.eta = bsdf_rec.eta;
        displaced_bsdf_rec.sampled_component = bsdf_rec.sampled_component;

        // Evaluate if we are in the same hemisphere
        if Frame::cos_theta(&bsdf_rec.wo.unwrap()) * Frame::cos_theta(&displaced_wo) <= 0.0 {
            Color3f::zeros()
        } else {
            self.bsdf.eval(&displaced_bsdf_rec) * self.scale
        }
    }

    fn pdf(&self, bsdf_rec: &BsdfRecord) -> Float {
        let mut displaced_its = bsdf_rec.its.clone();
        // Set displaced frame
        displaced_its.sh_frame = self.displaced_frame(bsdf_rec.its);

        // Transform local directions
        let displaced_wo = displaced_its.to_local(&bsdf_rec.its.to_world(&bsdf_rec.wo.unwrap()));
        displaced_its.wi = displaced_its.to_local(&bsdf_rec.its.to_world(&bsdf_rec.wi));

        // Create a new displaced query
        let mut displaced_bsdf_rec = BsdfRecord::from_its(&displaced_its).with_wo(displaced_wo);
        displaced_bsdf_rec.eta = bsdf_rec.eta;
        displaced_bsdf_rec.sampled_component = bsdf_rec.sampled_component;

        // Evaluate if we are in the same hemisphere
        if Frame::cos_theta(&bsdf_rec.wo.unwrap()) * Frame::cos_theta(&displaced_wo) <= 0.0 {
            0.0
        } else {
            self.bsdf.pdf(&displaced_bsdf_rec)
        }
    }

    fn sample_and_pdf(&self, _bsdf_rec: &mut BsdfRecord, _sample: Vector2f) -> (Color3f, Float) {
        todo!()
    }

    fn components(&self) -> BsdfComponent {
        self.bsdf.components()
    }
}

impl Debug for BumpMap {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "BumpMap [
            bsdf : {:?},
            transform : {:?}
            texture : {:?}
        ]",
            self.bsdf, self.transform, self.texture
        )
    }
}
