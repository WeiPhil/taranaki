use crate::utils::{Float, Int};

#[derive(Debug, Clone)]
pub struct RecFilter {
    pub radius: Float,
}

impl RecFilter {
    pub fn eval(&self, _x: Int, _y: Int) -> Float {
        1.0
    }
}
