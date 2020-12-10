use serde::{Deserialize, Deserializer};

use super::vector::{Matrix4f, Vector4f};

pub fn from_row_vectors<'de, D>(deserializer: D) -> Result<Matrix4f, D::Error>
where
    D: Deserializer<'de>,
{
    let s: [Vector4f; 4] = Deserialize::deserialize(deserializer)?;
    // do better hex decoding than this
    Ok(Matrix4f::from_rows(&[
        s[0].transpose(),
        s[1].transpose(),
        s[2].transpose(),
        s[3].transpose(),
    ]))
}
