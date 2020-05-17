//! A three-vector of floats, used as a color, coordinate, etc.

#[derive(Copy, Clone, Default, Debug)]
pub struct Vector3f(pub Float, pub Float, pub Float);

pub type Point3f = Vector3f;
pub type Normal3f = Vector3f;
pub type Color3f = Vector3f;

impl Vector3f {
    #[inline]
    pub fn dot(&self, other: Self) -> Float {
        self.zip_with(other, core::ops::Mul::mul)
            .reduce(core::ops::Add::add)
    }

    pub fn cross(&self, other: &Self) -> Self {
        Vector3f(
            self.1 * other.2 - self.2 * other.1,
            -(self.0 * other.2 - self.2 * other.0),
            self.0 * other.1 - self.1 * other.0,
        )
    }

    #[inline]
    pub fn norm(&self) -> Float {
        self.dot(*self).sqrt()
    }

    #[inline]
    pub fn norm_squared(&self) -> Float {
        self.dot(*self)
    }

    pub fn normalized(self) -> Self {
        self / self.norm()
    }

    #[inline]
    pub fn map(self, mut f: impl FnMut(Float) -> Float) -> Self {
        Vector3f(f(self.0), f(self.1), f(self.2))
    }

    #[inline]
    pub fn zip_with(self, other: Vector3f, mut f: impl FnMut(Float, Float) -> Float) -> Self {
        Vector3f(f(self.0, other.0), f(self.1, other.1), f(self.2, other.2))
    }

    #[inline]
    pub fn reduce(self, f: impl Fn(Float, Float) -> Float) -> Float {
        f(f(self.0, self.1), self.2)
    }

    #[inline]
    pub fn x(&self) -> Float {
        self.0
    }

    #[inline]
    pub fn y(&self) -> Float {
        self.0
    }

    #[inline]
    pub fn z(&self) -> Float {
        self.0
    }
}

/// Printing Vector3f
impl Display for Vector3f {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "[{},{},{}]", self.0, self.1, self.2)
    }
}

/// Broadcasts a single value to all vector lanes.
impl From<Float> for Vector3f {
    #[inline]
    fn from(v: Float) -> Self {
        Vector3f(v, v, v)
    }
}

/// Element-wise multiplication (Hadamard product). I have reservations about
/// making this available as `*`, but it sure is convenient...
impl std::ops::Mul for Vector3f {
    type Output = Vector3f;

    #[inline]
    fn mul(self, rhs: Vector3f) -> Self::Output {
        self.zip_with(rhs, std::ops::Mul::mul)
    }
}

/// `scalar * vector`
impl std::ops::Mul<Vector3f> for Float {
    type Output = Vector3f;

    #[inline]
    fn mul(self, rhs: Vector3f) -> Self::Output {
        Vector3f::from(self) * rhs
    }
}

/// `vector / scalar`
impl std::ops::Div<Float> for Vector3f {
    type Output = Vector3f;

    #[inline]
    fn div(self, rhs: Float) -> Self::Output {
        self.map(|x| x / rhs)
    }
}

impl std::ops::Add for Vector3f {
    type Output = Vector3f;

    #[inline]
    fn add(self, rhs: Vector3f) -> Self::Output {
        self.zip_with(rhs, std::ops::Add::add)
    }
}

impl std::ops::Add<Vector3f> for Float {
    type Output = Vector3f;

    #[inline]
    fn add(self, rhs: Vector3f) -> Self::Output {
        rhs.map(|x| self + x)
    }
}

impl std::ops::Sub for Vector3f {
    type Output = Vector3f;

    #[inline]
    fn sub(self, rhs: Vector3f) -> Self::Output {
        self.zip_with(rhs, std::ops::Sub::sub)
    }
}

impl std::ops::Neg for Vector3f {
    type Output = Vector3f;

    #[inline]
    fn neg(self) -> Self::Output {
        self.map(std::ops::Neg::neg)
    }
}

impl std::iter::Sum for Vector3f {
    #[inline]
    fn sum<I>(iter: I) -> Self
    where
        I: Iterator<Item = Self>,
    {
        iter.fold(Vector3f::default(), std::ops::Add::add)
    }
}

/// Names for vector lanes when used as a color.
#[derive(Copy, Clone, Debug)]
pub enum Channel {
    R,
    G,
    B,
}

use Channel::*;

impl ::std::ops::Index<Channel> for Vector3f {
    type Output = Float;

    fn index(&self, idx: Channel) -> &Self::Output {
        match idx {
            R => &self.0,
            G => &self.1,
            B => &self.2,
        }
    }
}

/// Names for vector lanes when used as a coordinate.
#[derive(Copy, Clone, Debug)]
pub enum Axis {
    X,
    Y,
    Z,
}

use super::Float;
use std::fmt::Display;
use Axis::*;

use num::Float as math;

impl ::std::ops::Index<Axis> for Vector3f {
    type Output = Float;

    fn index(&self, idx: Axis) -> &Self::Output {
        match idx {
            X => &self.0,
            Y => &self.1,
            Z => &self.2,
        }
    }
}

/// Reflects a ray in world space (further simplifcation possible once in local space)
pub fn reflect(w: Vector3f, n: Vector3f) -> Vector3f {
    w - (2.0 * w.dot(n) * n)
}

/// Refracts a ray in world space (/!\ assumes `w` and `n` as unit vectors
/// eta is also assumed to be defined as incident_eta / transmitted_eta
pub fn refract(w: Vector3f, n: Vector3f, eta: Float) -> Vector3f {
    let cos_theta = -w.dot(n);
    let r_parallel = eta * (w + cos_theta * n);
    let r_perp = -math::sqrt(1.0 - r_parallel.norm_squared()).sqrt() * n;
    r_parallel + r_perp
}
