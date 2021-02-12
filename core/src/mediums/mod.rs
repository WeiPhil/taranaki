pub mod homogeneous;

pub use homogeneous::Homogeneous;

#[enum_dispatch(ShapePlugin)]
#[derive(Debug)]
pub enum Medium {
    Homogeneous(Homogeneous),
}
#[derive(Debug, Clone)]
pub enum MediumRef<'medium> {
    Homogeneous(&'medium Homogeneous),
}
