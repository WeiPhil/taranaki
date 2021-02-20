use super::TexturePlugin;
use crate::base::{
    spectrum::{FromRGB, Spectrum},
    transform::{Transform2, Transform2Config},
    vector::*,
};
use crate::gen_struct_config;
use std::fmt::Debug;

/// A checkerboard texture given two colors, the uv_scale defines the frequency of the pattern
/// TODO: Store spectrum representation!
#[derive(Clone)]
pub struct Checkerboard {
    color0: Color3f,
    color1: Color3f,
    transform: Transform2,
}

gen_struct_config!(CheckerboardConfig for Checkerboard, {
    color0: Color3f where "default_color0" = Color3f::new(0.0,0.0,0.0),
    color1: Color3f where "default_color1" = Color3f::new(1.0,1.0,1.0),
    transform: Transform2Config where "default_transform" = Transform2Config::default()
});

impl Checkerboard {
    /// Create a new diffuse BSDF with the given albedo
    pub fn new(config: CheckerboardConfig) -> Checkerboard {
        Checkerboard {
            color0: config.color0,
            color1: config.color1,
            transform: config.transform.into(),
        }
    }
}

impl TexturePlugin for Checkerboard {
    fn eval(&self, uv: &Point2f) -> Spectrum {
        let uv = self.transform * uv;
        if (uv.x - uv.x.floor() > 0.5) == (uv.y - uv.y.floor() > 0.5) {
            Spectrum::from_rgb(&self.color0)
        } else {
            Spectrum::from_rgb(&self.color1)
        }
    }

    fn eval_vector3f(&self, uv: &Point2f) -> Vector3f {
        let uv = self.transform * uv;
        if (uv.x - uv.x.floor() > 0.5) == (uv.y - uv.y.floor() > 0.5) {
            self.color0
        } else {
            self.color1
        }
    }

    fn mean(&self) -> Spectrum {
        0.5 * (Spectrum::from_rgb(&self.color0) + Spectrum::from_rgb(&self.color1))
    }
}

impl Debug for Checkerboard {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "CheckerboardTexture [ color0 = {}
                            color1 = {} ]",
            self.color0, self.color1
        )
    }
}
