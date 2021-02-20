use super::{vector::Color3f, Float};

/// Converts from linear rgb to luminance
#[inline]
pub fn rgb_to_lum(rgb: &Color3f) -> Float {
    0.2126 * rgb.x + 0.7152 * rgb.y + 0.0722 * rgb.z
}

/// Converts a a linear sRGB color into a gamma compressed sRGB color
/// by applying the correct gamma correction and clamping
/// to any srgb color. See (https://en.wikipedia.org/wiki/SRGB)
#[inline]
pub fn linear_to_srgb(linear_color: &Color3f) -> Color3f {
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

/// Converts a gamma compressed sRGB color to a linear sRGB applying inverse gamma correction.
/// See (https://en.wikipedia.org/wiki/SRGB)
#[inline]
pub fn srgb_to_linear(srbg: &Color3f) -> Color3f {
    let inv_gamma_function = |u: Float| -> Float {
        // Return uncorrected gamma
        if u <= 0.04045 {
            u / 12.92
        } else {
            ((u + 0.055) / 1.055).powf(2.4)
        }
    };
    srbg.map(inv_gamma_function)
}

/// Converts from the CIE XYZ tristimulus values to a linear sRGB color
#[inline]
pub fn xyz_to_rgb(xyz: &Color3f) -> Color3f {
    Color3f::new(
        3.240479 * xyz.x - 1.537150 * xyz.y - 0.498535 * xyz.z,
        -0.969256 * xyz.x + 1.875991 * xyz.y + 0.041556 * xyz.z,
        0.055648 * xyz.x - 0.204043 * xyz.y + 1.057311 * xyz.z,
    )
}

/// Converts from a linear sRGB color to the CIE XYZ tristimulus values
#[inline]
pub fn rgb_to_xyz(rgb: &Color3f) -> Color3f {
    Color3f::new(
        0.412453 * rgb.x + 0.357580 * rgb.y + 0.180423 * rgb.z,
        0.212671 * rgb.x + 0.715160 * rgb.y + 0.072169 * rgb.z,
        0.019334 * rgb.x + 0.119193 * rgb.y + 0.950227 * rgb.z,
    )
}

#[test]
fn conversion_srgb_linear() {
    use approx::abs_diff_eq;

    let srgb_color = Color3f::new(0.2, 0.5, 0.2);

    assert!(abs_diff_eq!(
        srgb_color,
        linear_to_srgb(&srgb_to_linear(&srgb_color))
    ))
}
