use serde::{de, Deserialize, Deserializer, Serialize};

pub mod sellmeier;

/// Different material identifiers that can be used to get measured data in certain bsdfs
#[derive(Clone, Debug, Copy, Serialize, PartialEq, Eq)]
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

/// Helper to safely parse a material
pub fn from_material<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<Material, D::Error> {
    match toml::Value::deserialize(deserializer)? {
        toml::Value::String(value) => match value.to_ascii_lowercase().as_ref() {
            "bk7" => Ok(Material::Bk7),
            "chrome" => Ok(Material::Chrome),
            "copper" => Ok(Material::Copper),
            "gold" => Ok(Material::Gold),
            "nitrobenzene" => Ok(Material::Nitrobenzene), 
            "water" => Ok(Material::Water),
            "heavy_water" => Ok(Material::HeavyWater),
            "chloroform" => Ok(Material::Chloroform),
            "ethanol" => Ok(Material::Ethanol),
            "carbon_disulfide" => Ok(Material::CarbonDisulfide),
            "carbon_tetrachloride" => Ok(Material::CarbonTetrachloride),
            "toluene" => Ok(Material::Toluene),
            _ => Err(de::Error::custom(
                "Material : expected one of 'bk7', 'chrome', 'copper', 'gold' 'nitrobenzene', 'water',
                 'heavy_water', 'chloroform', 'ethanol', 'carbon_disulfide', 'carbon_tetrachloride' or 'toluene'",
            )),
        },
        _ => Err(de::Error::custom(
            "Material : expected one of 'bk7', 'chrome', 'copper', 'gold' 'nitrobenzene', 'water',
                 'heavy_water', 'chloroform', 'ethanol', 'carbon_disulfide', 'carbon_tetrachloride' or 'toluene'",
        )),
    }
}

/// Helper to safely parse an optional material
pub fn from_optional_material<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<Option<Material>, D::Error> {
    match toml::Value::deserialize(deserializer)? {
        toml::Value::String(value) => match value.to_ascii_lowercase().as_ref() {
            "bk7" => Ok(Some(Material::Bk7)),
            "chrome" => Ok(Some(Material::Chrome)),
            "copper" => Ok(Some(Material::Copper)),
            "gold" => Ok(Some(Material::Gold)),
            "nitrobenzene" => Ok(Some(Material::Nitrobenzene)),
            "water" => Ok(Some(Material::Water)),
            "heavy_water" => Ok(Some(Material::HeavyWater)),
            "chloroform" => Ok(Some(Material::Chloroform)),
            "ethanol" => Ok(Some(Material::Ethanol)),
            "carbon_disulfide" => Ok(Some(Material::CarbonDisulfide)),
            "carbon_tetrachloride" => Ok(Some(Material::CarbonTetrachloride)),
            "toluene" => Ok(Some(Material::Toluene)),
            _ => Ok(None),
        },
        _ => Ok(None),
    }
}
