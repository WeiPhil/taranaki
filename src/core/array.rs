use std::fmt::Display;
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

extern crate num;

use num::{Float, NumCast, ToPrimitive};

#[derive(Debug, PartialEq)]
pub struct Vector3<T> {
    // array: [T; 3],
    x: T,
    y: T,
    z: T,
}

/// General Methods available for any Vector3<T>

impl<T: Copy> Vector3<T> {
    // Constructs a new Vector3 with values x,y,z
    pub fn new(x: T, y: T, z: T) -> Vector3<T> {
        Vector3 { x, y, z }
    }

    // Constructs a new Vector3 with all members equal to value
    pub fn same(value: T) -> Vector3<T> {
        Vector3 {
            x: value,
            y: value,
            z: value,
        }
    }
}

/// IntoIterator for Vector3<T>

impl<'a, T: Copy> IntoIterator for &'a Vector3<T> {
    type Item = T;
    type IntoIter = Vector3Iterator<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        Vector3Iterator {
            vector: self,
            index: 0,
        }
    }
}

pub struct Vector3Iterator<'a, T: Copy> {
    vector: &'a Vector3<T>,
    index: usize,
}

impl<'a, T: Copy> Iterator for Vector3Iterator<'a, T> {
    type Item = T;
    fn next(&mut self) -> Option<T> {
        let result = match self.index {
            0 => self.vector.x,
            1 => self.vector.y,
            2 => self.vector.z,
            _ => return None,
        };
        self.index += 1;
        Some(result)
    }
}

impl<T: Copy> IntoIterator for Vector3<T> {
    type Item = T;
    type IntoIter = Vector3IntoIterator<T>;

    fn into_iter(self) -> Self::IntoIter {
        Vector3IntoIterator {
            vector: self,
            index: 0,
        }
    }
}

pub struct Vector3IntoIterator<T> {
    vector: Vector3<T>,
    index: usize,
}

impl<T: Copy> Iterator for Vector3IntoIterator<T> {
    type Item = T;
    fn next(&mut self) -> Option<T> {
        let result = match self.index {
            0 => self.vector.x,
            1 => self.vector.y,
            2 => self.vector.z,
            _ => return None,
        };
        self.index += 1;
        Some(result)
    }
}

impl<T: Display> Display for Vector3<T> {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "[{},{},{}]", self.x, self.y, self.z)
    }
}

/// Implementations of public methods available for Vector3<T>

impl<T: Float> Vector3<T> {
    fn all_close(&self, other: &Vector3<T>) -> bool {
        // check if close x components
        for (a, b) in self.into_iter().zip(other.into_iter()) {
            let abs_a = a.abs();
            let abs_b = b.abs();
            let diff = (a - b).abs();

            let near;

            if a == b {
                // shortcut, handles infinities
                near = true;
            } else if a.is_zero() || b.is_zero() || (abs_a + abs_b < Float::min_value()) {
                // a or b is zero or both are extremely close to it
                // relative error is less meaningful here
                let eps_val: T = Float::epsilon();
                near = diff < (eps_val * Float::min_value());
            } else {
                // use relative error
                let max_val: T = Float::max_value();
                near = diff / max_val.min(abs_a + abs_b) < Float::epsilon();
            }
            if !near {
                return false;
            }
        }
        true
    }
}

/// ## Addition operators for Vector3<T>

/// Adds a Vector3<T> to a Vector3<T>
impl<T> Add<Vector3<T>> for Vector3<T>
where
    T: Add<Output = T>,
{
    // Means : will return a Vector3 that has been parameterized by whatever the result type of adding T is:
    type Output = Vector3<T>;

    fn add(self, other: Vector3<T>) -> Vector3<T> {
        Vector3 {
            x: self.x + other.x,
            y: self.y + other.y,
            z: self.z + other.z,
        }
    }
}

/// Adds a T to each component of a Vector3<T>
impl<T> Add<T> for Vector3<T>
where
    T: Add<Output = T> + Copy,
{
    type Output = Vector3<T>;

    fn add(self, other: T) -> Vector3<T> {
        Vector3 {
            x: self.x + other,
            y: self.y + other,
            z: self.z + other,
        }
    }
}

/// Adds a f32 to each component of a Vector3<f32>.
/// Note that this is less generic than the other way arround for now
impl Add<Vector3<f32>> for f32 {
    type Output = Vector3<f32>;

    fn add(self, other: Vector3<f32>) -> Vector3<f32> {
        Vector3 {
            x: self + other.x,
            y: self + other.y,
            z: self + other.z,
        }
    }
}

/// Adds a f64 to each component of a Vector3<f32>.
/// Note that this is less generic than the other way arround for now
impl Add<Vector3<f64>> for f64 {
    type Output = Vector3<f64>;

    fn add(self, other: Vector3<f64>) -> Vector3<f64> {
        Vector3 {
            x: self + other.x,
            y: self + other.y,
            z: self + other.z,
        }
    }
}

/// Adds a i32 to each component of a Vector3<i32>.
/// Note that this is less generic than the other way arround for now
impl Add<Vector3<i32>> for i32 {
    type Output = Vector3<i32>;

    fn add(self, other: Vector3<i32>) -> Vector3<i32> {
        Vector3 {
            x: self + other.x,
            y: self + other.y,
            z: self + other.z,
        }
    }
}

/// Adds a i64 to each component of a Vector3<i64>.
/// Note that this is less generic than the other way arround for now
impl Add<Vector3<i64>> for i64 {
    type Output = Vector3<i64>;

    fn add(self, other: Vector3<i64>) -> Vector3<i64> {
        Vector3 {
            x: self + other.x,
            y: self + other.y,
            z: self + other.z,
        }
    }
}

/// Adds T to Vector3<T> (mutable assign)
impl<T> AddAssign<T> for Vector3<T>
where
    T: AddAssign + Copy,
{
    fn add_assign(&mut self, value: T) {
        self.x += value;
        self.y += value;
        self.z += value;
    }
}

/// ## Subtraction operators for Vector3<T>

/// Subtracts a Vector3<T> to a Vector3<T>
impl<T> Sub<Vector3<T>> for Vector3<T>
where
    T: Sub<Output = T>,
{
    // Means : will return a Vector3 that has been parameterized by whatever the result type of adding T is:
    type Output = Vector3<T>;

    fn sub(self, other: Vector3<T>) -> Vector3<T> {
        Vector3 {
            x: self.x - other.x,
            y: self.y - other.y,
            z: self.z - other.z,
        }
    }
}

/// Subs a T to each component of a Vector3<T>
impl<T> Sub<T> for Vector3<T>
where
    T: Sub<Output = T> + Copy,
{
    type Output = Vector3<T>;

    fn sub(self, other: T) -> Vector3<T> {
        Vector3 {
            x: self.x - other,
            y: self.y - other,
            z: self.z - other,
        }
    }
}

/// Subtracts a f32 to each component of a Vector3<f32>.
/// Note that this is less generic than the other way arround for now
impl Sub<Vector3<f32>> for f32 {
    type Output = Vector3<f32>;

    fn sub(self, other: Vector3<f32>) -> Vector3<f32> {
        Vector3 {
            x: self - other.x,
            y: self - other.y,
            z: self - other.z,
        }
    }
}

/// Subtracts a f64 to each component of a Vector3<f32>.
/// Note that this is less generic than the other way arround for now
impl Sub<Vector3<f64>> for f64 {
    type Output = Vector3<f64>;

    fn sub(self, other: Vector3<f64>) -> Vector3<f64> {
        Vector3 {
            x: self - other.x,
            y: self - other.y,
            z: self - other.z,
        }
    }
}

/// Subtracts a i32 to each component of a Vector3<i32>.
/// Note that this is less generic than the other way arround for now
impl Sub<Vector3<i32>> for i32 {
    type Output = Vector3<i32>;

    fn sub(self, other: Vector3<i32>) -> Vector3<i32> {
        Vector3 {
            x: self - other.x,
            y: self - other.y,
            z: self - other.z,
        }
    }
}

/// Subtracts a i64 to each component of a Vector3<i64>.
/// Note that this is less generic than the other way arround for now
impl Sub<Vector3<i64>> for i64 {
    type Output = Vector3<i64>;

    fn sub(self, other: Vector3<i64>) -> Vector3<i64> {
        Vector3 {
            x: self - other.x,
            y: self - other.y,
            z: self - other.z,
        }
    }
}

/// Subtracts T to Vector3<T> (mutable assign)
impl<T> SubAssign<T> for Vector3<T>
where
    T: SubAssign + Copy,
{
    fn sub_assign(&mut self, value: T) {
        self.x -= value;
        self.y -= value;
        self.z -= value;
    }
}

/// ## Multiplication operators for Vector3<T>

/// Multiplies a Vector3<T> component wise with a Vector3<T>
impl<T> Mul<Vector3<T>> for Vector3<T>
where
    T: Mul<Output = T>,
{
    // Means : will return a Vector3 that has been parameterized by whatever the result type of adding T is:
    type Output = Vector3<T>;

    fn mul(self, other: Vector3<T>) -> Vector3<T> {
        Vector3 {
            x: self.x * other.x,
            y: self.y * other.y,
            z: self.z * other.z,
        }
    }
}

/// Multiplies by T each component of a Vector3<T>
impl<T> Mul<T> for Vector3<T>
where
    T: Mul<Output = T> + Copy,
{
    type Output = Vector3<T>;

    fn mul(self, other: T) -> Vector3<T> {
        Vector3 {
            x: self.x * other,
            y: self.y * other,
            z: self.z * other,
        }
    }
}

/// Multiplies by a f32 each component of a Vector3<f32>.
/// Note that this is less generic than the other way arround for now
impl Mul<Vector3<f32>> for f32 {
    type Output = Vector3<f32>;

    fn mul(self, other: Vector3<f32>) -> Vector3<f32> {
        Vector3 {
            x: self * other.x,
            y: self * other.y,
            z: self * other.z,
        }
    }
}

/// Multiplies by a f64 each component of a Vector3<f64>.
/// Note that this is less generic than the other way arround for now
impl Mul<Vector3<f64>> for f64 {
    type Output = Vector3<f64>;

    fn mul(self, other: Vector3<f64>) -> Vector3<f64> {
        Vector3 {
            x: self * other.x,
            y: self * other.y,
            z: self * other.z,
        }
    }
}

/// Multiplies by a i32 each component of a Vector3<i32>.
/// Note that this is less generic than the other way arround for now
impl Mul<Vector3<i32>> for i32 {
    type Output = Vector3<i32>;

    fn mul(self, other: Vector3<i32>) -> Vector3<i32> {
        Vector3 {
            x: self * other.x,
            y: self * other.y,
            z: self * other.z,
        }
    }
}

/// Multiplies by a i64 each component of a Vector3<i64>.
/// Note that this is less generic than the other way arround for now
impl Mul<Vector3<i64>> for i64 {
    type Output = Vector3<i64>;

    fn mul(self, other: Vector3<i64>) -> Vector3<i64> {
        Vector3 {
            x: self * other.x,
            y: self * other.y,
            z: self * other.z,
        }
    }
}

/// Multiplies a Vector3<T> by T (mutable assign)
impl<T> MulAssign<T> for Vector3<T>
where
    T: MulAssign + Copy,
{
    fn mul_assign(&mut self, value: T) {
        self.x *= value;
        self.y *= value;
        self.z *= value;
    }
}

/// ## Division operators for Vector3<T>

/// Divides a Vector3<T> component wise with a Vector3<T>
impl<T> Div<Vector3<T>> for Vector3<T>
where
    T: Div<Output = T>,
{
    // Means : will return a Vector3 that has been parameterized by whatever the result type of adding T is:
    type Output = Vector3<T>;

    fn div(self, other: Vector3<T>) -> Vector3<T> {
        Vector3 {
            x: self.x / other.x,
            y: self.y / other.y,
            z: self.z / other.z,
        }
    }
}

/// Divides by T each component of a Vector3<T>
impl<T> Div<T> for Vector3<T>
where
    T: Div<Output = T> + Copy,
{
    type Output = Vector3<T>;

    fn div(self, other: T) -> Vector3<T> {
        Vector3 {
            x: self.x / other,
            y: self.y / other,
            z: self.z / other,
        }
    }
}

/// Divides by a f32 each component of a Vector3<f32>.
/// Note that this is less generic than the other way arround for now
impl Div<Vector3<f32>> for f32 {
    type Output = Vector3<f32>;

    fn div(self, other: Vector3<f32>) -> Vector3<f32> {
        Vector3 {
            x: self / other.x,
            y: self / other.y,
            z: self / other.z,
        }
    }
}

/// Divides by a f64 each component of a Vector3<f64>.
/// Note that this is less generic than the other way arround for now
impl Div<Vector3<f64>> for f64 {
    type Output = Vector3<f64>;

    fn div(self, other: Vector3<f64>) -> Vector3<f64> {
        Vector3 {
            x: self / other.x,
            y: self / other.y,
            z: self / other.z,
        }
    }
}

/// Divides by a i32 each component of a Vector3<i32>.
/// Note that this is less generic than the other way arround for now
impl Div<Vector3<i32>> for i32 {
    type Output = Vector3<i32>;

    fn div(self, other: Vector3<i32>) -> Vector3<i32> {
        Vector3 {
            x: self / other.x,
            y: self / other.y,
            z: self / other.z,
        }
    }
}

/// Divides by a i64 each component of a Vector3<i64>.
/// Note that this is less generic than the other way arround for now
impl Div<Vector3<i64>> for i64 {
    type Output = Vector3<i64>;

    fn div(self, other: Vector3<i64>) -> Vector3<i64> {
        Vector3 {
            x: self / other.x,
            y: self / other.y,
            z: self / other.z,
        }
    }
}

/// Divides a Vector3<T> by T (mutable assign)
impl<T> DivAssign<T> for Vector3<T>
where
    T: DivAssign + Copy,
{
    fn div_assign(&mut self, value: T) {
        self.x /= value;
        self.y /= value;
        self.z /= value;
    }
}

impl<T> Neg for Vector3<T>
where
    T: Neg<Output = T>,
{
    type Output = Vector3<T>;

    fn neg(self) -> Vector3<T> {
        Vector3 {
            x: -self.x,
            y: -self.y,
            z: -self.z,
        }
    }
}

/// Tests for Vector3

#[cfg(test)]
mod tests {
    use crate::core::{Vector3f, Vector3i};

    #[test]
    fn vector3f_add() {
        // vector + vector
        let v1 = Vector3f::new(0.1, 0.2, 0.3);
        let v2 = Vector3f::new(0.1, 0.3, 0.1);
        let v3 = Vector3f::new(0.2, 0.5, 0.4);

        assert_eq!(v3, v1 + v2);

        // vector + T (mutable)
        let mut v1 = Vector3f::new(0.1, 0.2, 0.3);
        v1 += 0.2;
        let v2 = Vector3f::new(0.3, 0.4, 0.5);
        assert_eq!(v1, v2);

        // vector + T (moved)
        let v1 = 0.2 + Vector3f::new(0.1, 0.2, 0.3);
        let v1_bis = Vector3f::new(0.1, 0.2, 0.3) + 0.2;
        let v2 = Vector3f::new(0.3, 0.4, 0.5);
        assert_eq!(v1, v2);
        assert_eq!(v1_bis, v2);
    }

    #[test]
    fn vector3f_add_assign() {}

    #[test]
    fn vector3f_mul_assign() {
        let mut v1 = Vector3f::new(0.1, 0.2, 0.3);
        v1 *= 2.0;
        let v2 = Vector3f::new(0.2, 0.4, 0.6);
        assert!(v1.all_close(&v2));
    }

    #[test]
    fn vector3f_mul() {
        let v1 = Vector3f::new(0.1, 0.2, 0.3);
        let v2 = Vector3f::new(0.1, 0.3, 0.1);
        let v3 = Vector3f::new(0.01, 0.06, 0.03);

        assert!((v1 * v2).all_close(&v3));
    }

    #[test]
    fn vector3f_neg() {
        let mut v1 = Vector3f::new(0.1, 0.2, 0.3);
        v1 = -v1;
        let v2 = Vector3f::new(-0.1, -0.2, -0.3);
        assert_eq!(v1, v2);
    }

    #[test]
    fn vector3f_div_assign() {
        let mut v1 = Vector3f::new(0.1, 0.2, 0.3);
        v1 /= 2.0;
        let v2 = Vector3f::new(0.05, 0.1, 0.15);
        assert_eq!(v1, v2);
    }

    #[test]
    fn vector3f_sub_all_close() {
        let v1 = Vector3f::new(0.1, 0.2, 0.3);
        let v2 = Vector3f::new(0.1, 0.3, 0.1);
        let v3 = Vector3f::new(0.0, -0.1, 0.2);

        assert!((v1 - v2).all_close(&v3));

        let v1 = Vector3f::new(0.1, 0.2, 0.3);
        let v2 = Vector3f::new(0.1, 0.3, 0.1);
        let v3 = Vector3f::new(0.0, -0.1, 0.2);
        let v4 = Vector3f::new(0.0000000001, -0.000001, 0.00001);

        assert!(!(v1 - v2 + v4).all_close(&v3));

        let v1 = Vector3i::new(1, 2, 3);
        let v2 = Vector3i::new(1, 3, 1);
        let v3 = Vector3i::new(0, -1, 2);

        assert_eq!(v1 - v2, v3);
    }

    #[test]
    fn vector3f_into_iter() {
        let v1 = Vector3f::new(0.1, 0.2, 0.3);

        // Non destructive iterator over the reference
        for component in &v1 {
            println!("{}", component);
        }

        // Consumes v1
        for component in v1 {
            println!("{}", component);
        }
    }
}
