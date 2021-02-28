pub mod bitmap;
pub mod checkerboard;
pub mod constant;

use crate::base::{
    records::ItsRecord,
    spectrum::{rgb::RgbSpectrum, Spectrum},
    vector::*,
};
use crate::gen_enum_config;
pub use bitmap::Bitmap as BitmapTexture;
pub use bitmap::BitmapConfig as BitmapTextureConfig;
pub use checkerboard::Checkerboard as CheckerboardTexture;
pub use checkerboard::CheckerboardConfig as CheckerboardTextureConfig;
pub use constant::Constant as ConstantTexture;
pub use constant::ConstantConfig as ConstantTextureConfig;

#[cfg(feature = "spectral")]
use crate::base::spectrum::Wavelengths;

#[enum_dispatch(TexturePlugin)]
#[derive(Debug, Clone)]
pub enum Texture {
    Constant(ConstantTexture),
    Checkerboard(CheckerboardTexture),
    Bitmap(BitmapTexture),
}

gen_enum_config!(TextureConfig for Texture, {
    Constant as "constant" : ConstantTextureConfig,
    Checkerboard as "checkerboard" : CheckerboardTextureConfig,
    Bitmap as "bitmap" : BitmapTextureConfig,
});

impl From<RgbSpectrum> for TextureConfig {
    /// Creates a constant texture config when only a color is specified
    fn from(rgb_spectrum: RgbSpectrum) -> Self {
        TextureConfig::Constant(ConstantTextureConfig {
            value: rgb_spectrum,
        })
    }
}

#[enum_dispatch]
pub trait TexturePlugin {
    /// Evaluates the underlying texture at a the given intersection
    fn eval(&self, its: &ItsRecord) -> Spectrum;

    /// Evaluates the underlying texture at a the given texture coordinate
    #[cfg(feature = "rgb")]
    fn eval_at(&self, uv: &Point2f) -> Spectrum;

    /// Evaluates the underlying texture at a the given texture coordinate and wavelengths
    #[cfg(feature = "spectral")]
    fn eval_at(&self, uv: &Point2f, wavelengths: &Wavelengths) -> Spectrum;

    /// Evaluates the raw underlying data as a vector of three floats at a the given texture coordinate
    /// ( This is usefull when using normal maps or bump maps for example)
    fn eval_float3(&self, uv: &Point2f) -> Vector3f;
    /// Returns the mean value of the texture assuming elements of the texture to be vector of three floats
    /// TODO: Remove when the roughplastic doesn't need this anymore
    fn mean_float3(&self) -> Vector3f;
}
