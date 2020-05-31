pub mod homogeneous;

pub use homogeneous::Homogeneous;

pub enum Medium {
    Homogeneous(Homogeneous),
}
