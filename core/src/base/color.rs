use super::{vector::Color3f, Float};

/// Converts from linear rgb to luminance
#[inline]
pub fn rgb_to_lum(rgb: &Color3f) -> Float {
    0.2126 * rgb.x + 0.7152 * rgb.y + 0.0722 * rgb.z
}
