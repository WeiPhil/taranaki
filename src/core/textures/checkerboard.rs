use super::{Constant, TexturePlugin};
use crate::utils::vector::*;
use std::fmt::Display;

/// A checkerboard texture given two colors, the uv_scale defines the frequency of the pattern
/// TODO : This should have use a transform
pub struct Checkerboard {
    color0: Constant,
    color1: Constant,
    uv_scale: Vector2f,
}

impl Checkerboard {
    /// Create a new diffuse BSDF with the given albedo
    pub fn new(color0: Color3f, color1: Color3f, uv_scale: Vector2f) -> Checkerboard {
        Checkerboard {
            color0: Constant::new(color0),
            color1: Constant::new(color1),
            uv_scale: uv_scale,
        }
    }
}

impl TexturePlugin for Checkerboard {
    fn eval(&self, uv: Point2f, pos: Point3f) -> Color3f {
        let scaled_uv = Point2f::new(uv.x * self.uv_scale.x, uv.y * self.uv_scale.y);
        if (scaled_uv.x - scaled_uv.x.floor() > 0.5) == (scaled_uv.y - scaled_uv.y.floor() > 0.5) {
            self.color0.eval(uv, pos)
        } else {
            self.color1.eval(uv, pos)
        }
    }
}

/// Printing Checkerboard
impl Display for Checkerboard {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(
            fmt,
            "Checkerboard [ color0 = {}
                            color1 = {} ]",
            self.color0, self.color1
        )
    }
}
