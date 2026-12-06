use serde::{de, Deserialize, Deserializer, Serialize};

use crate::base::configparsing::{Configurable, TnkiConfigId};

pub mod sellmeier;

/// Different material identifiers that can be used to get measured data in certain bsdfs
#[derive(Clone, Debug, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Material {
    Bk7,
    Chrome,
    Copper,
    Gold,
    Nitrobenzene,
    Water,
    HeavyWater,
    Chloroform,
    Ethanol,
    CarbonDisulfide,
    CarbonTetrachloride,
    Toluene,
}

impl Default for Material {
    fn default() -> Self {
        Material::Bk7
    }
}

impl Configurable for Material {
    fn id(&self) -> TnkiConfigId {
        TnkiConfigId::invalid()
    }
}

impl Material {
    /// Returns wether the material has known sellmeier coefficients
    pub fn has_sellmeier_coeffs(&self) -> bool {
        matches!(
            self,
            Material::Bk7
                | Material::Nitrobenzene
                | Material::Water
                | Material::HeavyWater
                | Material::Chloroform
                | Material::Ethanol
                | Material::CarbonDisulfide
                | Material::CarbonTetrachloride
                | Material::Toluene
        )
    }
}

pub static MATERIALS: [Material; 12] = [
    Material::Bk7,
    Material::Chrome,
    Material::Copper,
    Material::Gold,
    Material::Nitrobenzene,
    Material::Water,
    Material::HeavyWater,
    Material::Chloroform,
    Material::Ethanol,
    Material::CarbonDisulfide,
    Material::CarbonTetrachloride,
    Material::Toluene,
];

pub static MATERIALS_STR: [&'static str; 12] = [
    "Bk7",
    "Chrome",
    "Copper",
    "Gold",
    "Nitrobenzene",
    "Water",
    "Heavy Water",
    "Chloroform",
    "Ethanol",
    "Carbon Disulfide",
    "Carbon Tetrachloride",
    "Toluene",
];

fn parse_material_str(value: &str) -> Option<Material> {
    match value.to_ascii_lowercase().as_str() {
        "bk7" => Some(Material::Bk7),
        "chrome" => Some(Material::Chrome),
        "copper" => Some(Material::Copper),
        "gold" => Some(Material::Gold),
        "nitrobenzene" => Some(Material::Nitrobenzene),
        "water" => Some(Material::Water),
        "heavy_water" | "heavywater" | "heavy water" => Some(Material::HeavyWater),
        "chloroform" => Some(Material::Chloroform),
        "ethanol" => Some(Material::Ethanol),
        "carbon_disulfide" | "carbondisulfide" | "carbon disulfide" => {
            Some(Material::CarbonDisulfide)
        }
        "carbon_tetrachloride" | "carbontetrachloride" | "carbon tetrachloride" => {
            Some(Material::CarbonTetrachloride)
        }
        "toluene" => Some(Material::Toluene),
        _ => None,
    }
}

/// Helper to safely parse a material
pub fn from_material<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<Material, D::Error> {
    match toml::Value::deserialize(deserializer)? {
        toml::Value::String(value) => parse_material_str(&value).ok_or_else(|| {
            de::Error::custom(
                "Material : expected one of 'bk7', 'chrome', 'copper', 'gold', 'nitrobenzene', 'water', \
                 'heavy_water', 'chloroform', 'ethanol', 'carbon_disulfide', 'carbon_tetrachloride' or 'toluene'",
            )
        }),
        _ => Err(de::Error::custom(
            "Material : expected one of 'bk7', 'chrome', 'copper', 'gold', 'nitrobenzene', 'water', \
             'heavy_water', 'chloroform', 'ethanol', 'carbon_disulfide', 'carbon_tetrachloride' or 'toluene'",
        )),
    }
}

/// Helper to safely parse an optional material
pub fn from_optional_material<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<Option<Material>, D::Error> {
    match toml::Value::deserialize(deserializer)? {
        toml::Value::String(value) if value.is_empty() => Ok(None),
        toml::Value::String(value) => parse_material_str(&value).map(Some).ok_or_else(|| {
            de::Error::custom(
                "Material : expected one of 'bk7', 'chrome', 'copper', 'gold', 'nitrobenzene', 'water', \
                 'heavy_water', 'chloroform', 'ethanol', 'carbon_disulfide', 'carbon_tetrachloride' or 'toluene'",
            )
        }),
        _ => Ok(None),
    }
}
