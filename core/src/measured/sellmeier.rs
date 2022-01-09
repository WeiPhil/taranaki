use super::{from_material, Material};
use crate::{base::vector::Vector3f, gen_struct_config};
use serde::{Deserialize, Serialize};
/// Represents a material with Sellmeier coefficients for dispersion
#[derive(Debug, Clone)]
pub struct SellmeierCoeffs {
    // B1 B2 and B3 coefficients in micrometers
    pub b: Vector3f,
    // C1, C2 and C3 coefficients in micrometers
    pub c: Vector3f,
}

/// Structure used to parse a single scene
#[derive(Deserialize, Serialize, Debug)]
struct SellmeierData {
    sellmeier: Vec<SellmeierCoeffsConfig>,
}

gen_struct_config!(SellmeierCoeffsConfig for SellmeierCoeffs, {
    #[serde(deserialize_with="from_material")]
    material: Material = Material::Bk7,
    b: Vector3f = Vector3f::new(1.03961212,0.231792344,1.01046945),
    c: Vector3f = Vector3f::new(0.00600069867,0.0200179144,103.560653),
});

impl From<Material> for SellmeierCoeffs {
    fn from(material: Material) -> Self {
        let toml_string = include_str!("../../../data/materials/sellmeier.data").to_string();
        let data: SellmeierData = toml::from_str(&toml_string).unwrap();
        for sellmeier in data.sellmeier {
            if material == sellmeier.material {
                return sellmeier.into();
            }
        }
        panic!(
            "The material {:?} was not found in data/materials/sellmeier.data !",
            material
        );
    }
}

/// This should only be used privately
impl From<SellmeierCoeffsConfig> for SellmeierCoeffs {
    fn from(config: SellmeierCoeffsConfig) -> SellmeierCoeffs {
        SellmeierCoeffs {
            b: config.b,
            c: config.c,
        }
    }
}

#[test]
fn sellmeier_bk7() {
    let coeffs = SellmeierCoeffs::from(Material::Bk7);

    assert_eq!(coeffs.b, Vector3f::new(1.03961212, 0.231792344, 1.01046945));
    assert_eq!(
        coeffs.c,
        Vector3f::new(0.00600069867, 0.0200179144, 103.560653)
    );
}

#[cfg(feature = "gui")]
mod gui {

    use super::*;
    use crate::base::configparsing::ui::UpdateWith;

    impl UpdateWith<SellmeierCoeffsConfig> for SellmeierCoeffs {}
}
