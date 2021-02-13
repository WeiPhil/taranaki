use super::{vector::Color3f, Float};

/// Converts from linear rgb to luminance
#[inline]
pub fn rgb_to_lum(rgb: &Color3f) -> Float {
    0.2126 * rgb.x + 0.7152 * rgb.y + 0.0722 * rgb.z
}

/// Converts a a linear RGB color into srgb by applying the correct gamma correction and clamping
/// to any srgb color. See (https://en.wikipedia.org/wiki/SRGB)
pub fn linear_to_srgb(linear_color: Color3f) -> Color3f {
    let gamma_function = |u: Float| -> Float {
        let gamma_corrected = if u <= 0.0031308 {
            12.92 * u
        } else {
            1.055 * u.powf(1.0 / 2.4) - 0.055
        };
        gamma_corrected.clamp(0.0, 1.0)
    };
    linear_color.map(gamma_function)
}

/// Converts an srgb color to linear applying inverse gamma correction.
/// See (https://en.wikipedia.org/wiki/SRGB)
pub fn srgb_to_linear(srbg_color: Color3f) -> Color3f {
    let inv_gamma_function = |u: Float| -> Float {
        // Return uncorrected gamma
        if u <= 0.04045 {
            u / 12.92
        } else {
            ((u + 0.055) / 1.055).powf(2.4)
        }
    };
    srbg_color.map(inv_gamma_function)
}

#[test]
fn conversion_srgb_linear() {
    use approx::abs_diff_eq;

    let srgb_color = Color3f::new(0.2, 0.5, 0.2);

    assert!(abs_diff_eq!(
        srgb_color,
        linear_to_srgb(srgb_to_linear(srgb_color))
    ))
}
