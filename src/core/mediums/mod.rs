pub mod homogeneous;

pub use homogeneous::Homogeneous;

#[derive(Debug)]
pub enum Medium {
    Homogeneous(Homogeneous),
}
