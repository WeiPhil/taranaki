use crate::utils::Float;

#[derive(Debug, Clone)]
pub struct RecFilter {
    pub radius: Float,
}

impl RecFilter {
    pub fn eval(&self, _x: Float, _y: Float) -> Float {
        1.0
    }
}
