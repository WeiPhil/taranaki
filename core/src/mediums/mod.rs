pub mod homogeneous;

pub use homogeneous::Homogeneous;

#[derive(Debug)]
pub enum Medium {
    Homogeneous(Homogeneous),
}

#[derive(Debug)]
pub enum MediumRef<'medium> {
    Homogeneous(&'medium Homogeneous),
}
