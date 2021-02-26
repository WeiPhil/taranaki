pub mod bitmap;
pub mod checkerboard;
pub mod constant;

use crate::base::{
    records::ItsRecord,
    spectrum::{Spectrum, SpectrumConfig},
    vector::*,
};
use crate::gen_enum_config;
pub use bitmap::Bitmap as BitmapTexture;
pub use bitmap::BitmapConfig as BitmapTextureConfig;
pub use checkerboard::Checkerboard as CheckerboardTexture;
pub use checkerboard::CheckerboardConfig as CheckerboardTextureConfig;
pub use constant::Constant as ConstantTexture;
pub use constant::ConstantConfig as ConstantTextureConfig;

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

impl From<SpectrumConfig> for TextureConfig {
    /// Creates a constant texture config when only a color is specified
    fn from(config: SpectrumConfig) -> Self {
        TextureConfig::Constant(ConstantTextureConfig { value: config })
    }
}

#[enum_dispatch]
pub trait TexturePlugin {
    /// Evaluates the underlying texture at a the given intersection
    fn eval(&self, its: &ItsRecord) -> Spectrum;

    /// Evaluates the underlying texture at a the given texture coordinate
    #[cfg(feature = "rgb")]
    fn eval_uv(&self, uv: &Point2f) -> Spectrum;

    /// Evaluates the underlying texture at a the given texture coordinate and wavelengths
    #[cfg(feature = "spectral")]
    fn eval_uv(&self, uv: &Point2f, wavelengths: &Wavelengths) -> Spectrum;

    /// Evaluates the raw underlying data as a vector of three floats at a the given texture coordinate
    /// ( This is usefull when using normal maps or bump maps for example)
    fn eval_float3(&self, uv: &Point2f) -> Vector3f;
    /// Returns the mean spectrum of the texture
    fn mean(&self) -> Spectrum;
}
