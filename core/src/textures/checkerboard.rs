use super::TexturePlugin;
use crate::gen_struct_config;
use crate::utils::vector::*;
use std::fmt::Display;

/// A checkerboard texture given two colors, the uv_scale defines the frequency of the pattern
/// TODO : This should have use a transform
#[derive(Debug, Clone)]
pub struct Checkerboard {
    color0: Color3f,
    color1: Color3f,
    uv_scale: Vector2f,
}

gen_struct_config!(CheckerboardConfig for Checkerboard, {
    color0: Color3f where "default_color0" = Color3f::new(0.0,0.0,0.0),
    color1: Color3f where "default_color1" = Color3f::new(1.0,1.0,1.0),
    uv_scale: Vector2f where "default_uv_scale" = Vector2f::new(1.0,1.0)
});

impl Checkerboard {
    /// Create a new diffuse BSDF with the given albedo
    pub fn new(config: CheckerboardConfig) -> Checkerboard {
        Checkerboard {
            color0: config.color0,
            color1: config.color1,
            uv_scale: config.uv_scale,
        }
    }
}

impl TexturePlugin for Checkerboard {
    fn eval(&self, uv: Point2f, _pos: Point3f) -> Color3f {
        let scaled_uv = Point2f::new(uv.x * self.uv_scale.x, uv.y * self.uv_scale.y);
        if (scaled_uv.x - scaled_uv.x.floor() > 0.5) == (scaled_uv.y - scaled_uv.y.floor() > 0.5) {
            self.color0
        } else {
            self.color1
        }
    }
}

/// Printing Checkerboard
impl Display for Checkerboard {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "CheckerboardTexture [ color0 = {}
                            color1 = {} ]",
            self.color0, self.color1
        )
    }
}
