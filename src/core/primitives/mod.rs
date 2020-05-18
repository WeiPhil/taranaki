pub mod sphere;

pub use sphere::Sphere;

pub enum Primitive {
    Sphere(Sphere),
}
