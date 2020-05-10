use generic_array::typenum::{U2, U3, U4};
use generic_array::{ArrayLength, GenericArray};

use num::Float;
use std::array::IntoIter;
use std::default::Default;
use std::fmt::Display;
use std::ops::{
    Add, AddAssign, Deref, DerefMut, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign,
};

#[derive(Debug, Default, PartialEq, Clone)]
pub struct Array<T, N: ArrayLength<T>> {
    data: GenericArray<T, N>,
}

/// General Methods available for any Array<T,N>

impl<T, N: ArrayLength<T>> Array<T, N>
where
    T: Mul<Output = T> + Add<Output = T> + AddAssign + Default + Copy,
{
    // dot product between two vectors
    pub fn dot(&self, other: &Array<T, N>) -> T {
        let mut result = T::default();
        for (&a, &b) in self.data.iter().zip(&other.data) {
            result += a * b;
        }
        result
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }
}

impl<T, N> Deref for Array<T, N>
where
    N: ArrayLength<T>,
{
    type Target = GenericArray<T, N>;

    fn deref(&self) -> &Self::Target {
        &self.data
    }
}

impl<T, N> DerefMut for Array<T, N>
where
    N: ArrayLength<T>,
{
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.data
    }
}

/// Printing arbitrary vectors
impl<T, N> Display for Array<T, N>
where
    T: Display + Default,
    N: ArrayLength<T>,
{
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        let iterator = self.data.iter();
        let mut string = String::from("[");
        let mut first = true;
        for elem in iterator {
            if first {
                string.push_str(&format!("{}", elem));
                first = false;
            } else {
                string.push_str(&format!(", {}", elem));
            }
        }
        write!(fmt, "{}]", string)
    }
}

/// Implementations of public methods available for Array<T : Float,N>

impl<T: Float, N: ArrayLength<T>> Array<T, N>
where
    T: Float + Default,
    N: ArrayLength<T>,
{
    pub fn all_close(&self, other: &Array<T, N>) -> bool {
        // check if close x components
        for (&a, &b) in self.data.iter().zip(other.data.iter()) {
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
        return true;
    }
}

/// ## Addition operators for Array<T,N>

/// Adds a Array<T,N> to a Array<T> (copy from ref version)
impl<'a, T, N> Add<&'a Array<T, N>> for Array<T, N>
where
    T: Add<Output = T> + Copy + Default,
    N: ArrayLength<T>,
{
    type Output = Array<T, N>;

    fn add(self, other: &'a Array<T, N>) -> Array<T, N> {
        let mut data = GenericArray::default();

        for ((res, &a), &b) in data.iter_mut().zip(&self.data).zip(&other.data) {
            *res = a + b;
        }

        Array { data }
    }
}

/// Adds a Array<T,N> to a Array<T> (move version)
impl<T, N> Add<Array<T, N>> for Array<T, N>
where
    T: Add<Output = T> + Clone + Default,
    N: ArrayLength<T>,
{
    type Output = Array<T, N>;

    fn add(self, other: Array<T, N>) -> Array<T, N> {
        let mut data = GenericArray::default();

        for (i, res) in data.iter_mut().enumerate() {
            // ok because we move the value here and never touch it again
            let b = unsafe { std::ptr::read(&other.data[i]) };
            *res = self.data[i].clone() + b;
        }

        Array { data }
    }
}

/// Adds a T to each component of a Array<T,N>  (move version)
impl<T, N> Add<T> for Array<T, N>
where
    T: Add<Output = T> + Copy + Default,
    N: ArrayLength<T>,
{
    type Output = Array<T, N>;

    fn add(self, other: T) -> Array<T, N> {
        let mut data = GenericArray::default();
        let mut self_iter = self.data.into_iter();

        for elem in data.iter_mut() {
            if let Some(a) = self_iter.next() {
                *elem = a + other;
            }
        }
        Array { data }
    }
}

/// Adds a f32 to each component of a Array<f32,N>.
/// Note that this is less generic than the other way arround for now
impl<N: ArrayLength<f32> + Default> Add<Array<f32, N>> for f32 {
    type Output = Array<f32, N>;

    fn add(self, other: Array<f32, N>) -> Array<f32, N> {
        let mut data = GenericArray::default();
        let mut other_iter = other.data.into_iter();

        for elem in data.iter_mut() {
            if let Some(a) = other_iter.next() {
                *elem = self + a
            }
        }
        Array { data }
    }
}

/// Adds a f64 to each component of a Array<f32,N>.
/// Note that this is less generic than the other way arround for now
impl<N: ArrayLength<f64>> Add<Array<f64, N>> for f64 {
    type Output = Array<f64, N>;

    fn add(self, other: Array<f64, N>) -> Array<f64, N> {
        let mut data = GenericArray::default();
        let mut other_iter = other.data.into_iter();

        for elem in data.iter_mut() {
            if let Some(a) = other_iter.next() {
                *elem = self + a
            }
        }
        Array { data }
    }
}

/// Adds a i32 to each component of a Array<i32,N>.
/// Note that this is less generic than the other way arround for now
impl<N: ArrayLength<i32>> Add<Array<i32, N>> for i32 {
    type Output = Array<i32, N>;

    fn add(self, other: Array<i32, N>) -> Array<i32, N> {
        let mut data = GenericArray::default();
        let mut other_iter = other.data.into_iter();

        for elem in data.iter_mut() {
            if let Some(a) = other_iter.next() {
                *elem = self + a
            }
        }
        Array { data }
    }
}

/// Adds a i64 to each component of a Array<i64,N>.
/// Note that this is less generic than the other way arround for now
impl<N: ArrayLength<i64>> Add<Array<i64, N>> for i64 {
    type Output = Array<i64, N>;

    fn add(self, other: Array<i64, N>) -> Array<i64, N> {
        let mut data = GenericArray::default();
        let mut other_iter = other.data.into_iter();

        for elem in data.iter_mut() {
            if let Some(a) = other_iter.next() {
                *elem = self + a
            }
        }
        Array { data }
    }
}

/// Adds T to Array<T,N> (mutable assign)
impl<T, N: ArrayLength<T>> AddAssign<T> for Array<T, N>
where
    T: AddAssign + Copy,
{
    fn add_assign(&mut self, value: T) {
        self.data[0] += value;
        self.data[1] += value;
        self.data[2] += value;
    }
}

/// Adds Array<T,N> to Array<T,N> (mutable assign)
impl<T, N: ArrayLength<T>> AddAssign<&Array<T, N>> for Array<T, N>
where
    T: AddAssign + Copy,
{
    fn add_assign(&mut self, other: &Array<T, N>) {
        for (i, elem) in self.data.iter_mut().enumerate() {
            *elem += other.data[i];
        }
    }
}

/// ## Subtraction operators for Array<T,N>

/// Subtracts a Array<T,N> to a Array<T,N>
impl<T, N: ArrayLength<T>> Sub<Array<T, N>> for Array<T, N>
where
    T: Sub<Output = T> + Copy + Default + Display,
{
    type Output = Array<T, N>;

    fn sub(self, other: Array<T, N>) -> Array<T, N> {
        let mut data = GenericArray::default();
        let mut other_iter = other.data.into_iter();
        let mut self_iter = self.data.into_iter();

        for elem in data.iter_mut() {
            if let (Some(a), Some(b)) = (self_iter.next(), other_iter.next()) {
                *elem = a - b;
            }
        }
        Array { data }
    }
}

/// Subs a T to each component of a Array<T,N>
impl<T, N: ArrayLength<T>> Sub<T> for Array<T, N>
where
    T: Sub<Output = T> + Copy + Default,
{
    type Output = Array<T, N>;

    fn sub(self, other: T) -> Array<T, N> {
        let mut data = GenericArray::default();
        let mut self_iter = self.data.into_iter();

        for elem in data.iter_mut() {
            if let Some(a) = self_iter.next() {
                *elem = a - other;
            }
        }
        Array { data }
    }
}

/// Subtracts a f32 to each component of a Array<f32,N>.
/// Note that this is less generic than the other way arround for now
impl<N: ArrayLength<f32>> Sub<Array<f32, N>> for f32 {
    type Output = Array<f32, N>;

    fn sub(self, other: Array<f32, N>) -> Array<f32, N> {
        let mut data = GenericArray::default();
        let mut other_iter = other.data.into_iter();

        for elem in data.iter_mut() {
            if let Some(a) = other_iter.next() {
                *elem = self - a
            }
        }
        Array { data }
    }
}

/// Subtracts a f64 to each component of a Array<f32,N>.
/// Note that this is less generic than the other way arround for now
impl<N: ArrayLength<f64>> Sub<Array<f64, N>> for f64 {
    type Output = Array<f64, N>;

    fn sub(self, other: Array<f64, N>) -> Array<f64, N> {
        let mut data = GenericArray::default();
        let mut other_iter = other.data.into_iter();

        for elem in data.iter_mut() {
            if let Some(a) = other_iter.next() {
                *elem = self - a
            }
        }
        Array { data }
    }
}

/// Subtracts a i32 to each component of a Array<i32,N>.
/// Note that this is less generic than the other way arround for now
impl<N: ArrayLength<i32>> Sub<Array<i32, N>> for i32 {
    type Output = Array<i32, N>;

    fn sub(self, other: Array<i32, N>) -> Array<i32, N> {
        let mut data = GenericArray::default();
        let mut other_iter = other.data.into_iter();

        for elem in data.iter_mut() {
            if let Some(a) = other_iter.next() {
                *elem = self - a
            }
        }
        Array { data }
    }
}

/// Subtracts a i64 to each component of a Array<i64,N>.
/// Note that this is less generic than the other way arround for now
impl<N: ArrayLength<i64>> Sub<Array<i64, N>> for i64 {
    type Output = Array<i64, N>;

    fn sub(self, other: Array<i64, N>) -> Array<i64, N> {
        let mut data = GenericArray::default();
        let mut other_iter = other.data.into_iter();

        for elem in data.iter_mut() {
            if let Some(a) = other_iter.next() {
                *elem = self - a
            }
        }
        Array { data }
    }
}

/// Subtracts T to Array<T,N> (mutable assign)
impl<T, N: ArrayLength<T>> SubAssign<T> for Array<T, N>
where
    T: SubAssign + Copy,
{
    fn sub_assign(&mut self, value: T) {
        self.data[0] -= value;
        self.data[1] -= value;
        self.data[2] -= value;
    }
}

/// ## Multiplication operators for Array<T,N>

/// Multiplies a Array<T,N> component wise with a Array<T,N>
impl<T, N: ArrayLength<T>> Mul<Array<T, N>> for Array<T, N>
where
    T: Mul<Output = T> + Copy + Default,
{
    type Output = Array<T, N>;

    fn mul(self, other: Array<T, N>) -> Array<T, N> {
        let mut data = GenericArray::default();
        let mut other_iter = other.data.into_iter();
        let mut self_iter = self.data.into_iter();

        for elem in data.iter_mut() {
            if let (Some(a), Some(b)) = (self_iter.next(), other_iter.next()) {
                *elem = a * b;
            }
        }
        Array { data }
    }
}

/// Multiplies by T each component of a Array<T,N>
impl<T, N: ArrayLength<T>> Mul<T> for Array<T, N>
where
    T: Mul<Output = T> + Copy + Default,
{
    type Output = Array<T, N>;

    fn mul(self, other: T) -> Array<T, N> {
        let mut data = GenericArray::default();
        let mut self_iter = self.data.into_iter();

        for elem in data.iter_mut() {
            if let Some(a) = self_iter.next() {
                *elem = a * other;
            }
        }
        Array { data }
    }
}

/// Multiplies by a f32 each component of a Array<f32,N>.
/// Note that this is less generic than the other way arround for now
impl<N: ArrayLength<f32>> Mul<Array<f32, N>> for f32 {
    type Output = Array<f32, N>;

    fn mul(self, other: Array<f32, N>) -> Array<f32, N> {
        let mut data = GenericArray::default();
        let mut other_iter = other.data.into_iter();

        for elem in data.iter_mut() {
            if let Some(a) = other_iter.next() {
                *elem = self * a
            }
        }
        Array { data }
    }
}

/// Multiplies by a f64 each component of a Array<f64,N>.
/// Note that this is less generic than the other way arround for now
impl<N: ArrayLength<f64>> Mul<Array<f64, N>> for f64 {
    type Output = Array<f64, N>;

    fn mul(self, other: Array<f64, N>) -> Array<f64, N> {
        let mut data = GenericArray::default();
        let mut other_iter = other.data.into_iter();

        for elem in data.iter_mut() {
            if let Some(a) = other_iter.next() {
                *elem = self * a
            }
        }
        Array { data }
    }
}

/// Multiplies by a i32 each component of a Array<i32,N>.
/// Note that this is less generic than the other way arround for now
impl<N: ArrayLength<i32>> Mul<Array<i32, N>> for i32 {
    type Output = Array<i32, N>;

    fn mul(self, other: Array<i32, N>) -> Array<i32, N> {
        let mut data = GenericArray::default();
        let mut other_iter = other.data.into_iter();

        for elem in data.iter_mut() {
            if let Some(a) = other_iter.next() {
                *elem = self * a
            }
        }
        Array { data }
    }
}

/// Multiplies by a i64 each component of a Array<i64,N>.
/// Note that this is less generic than the other way arround for now
impl<N: ArrayLength<i64>> Mul<Array<i64, N>> for i64 {
    type Output = Array<i64, N>;

    fn mul(self, other: Array<i64, N>) -> Array<i64, N> {
        let mut data = GenericArray::default();
        let mut other_iter = other.data.into_iter();

        for elem in data.iter_mut() {
            if let Some(a) = other_iter.next() {
                *elem = self * a
            }
        }
        Array { data }
    }
}

/// Multiplies a Array<T,N> by T (mutable assign)
impl<T, N: ArrayLength<T>> MulAssign<T> for Array<T, N>
where
    T: MulAssign + Copy,
{
    fn mul_assign(&mut self, value: T) {
        self.data[0] *= value;
        self.data[1] *= value;
        self.data[2] *= value;
    }
}

/// ## Division operators for Array<T,N>

/// Divides a Array<T,N> component wise with a Array<T,N>
impl<T, N: ArrayLength<T>> Div<Array<T, N>> for Array<T, N>
where
    T: Div<Output = T> + Copy + Default,
{
    // Means : will return a Array that has been parameterized by whatever the result type of adding T is:
    type Output = Array<T, N>;

    fn div(self, other: Array<T, N>) -> Array<T, N> {
        let mut data = GenericArray::default();
        let mut other_iter = other.data.into_iter();
        let mut self_iter = self.data.into_iter();

        for elem in data.iter_mut() {
            if let (Some(a), Some(b)) = (self_iter.next(), other_iter.next()) {
                *elem = a / b;
            }
        }
        Array { data }
    }
}

/// Divides by T each component of a Array<T,N>
impl<T, N: ArrayLength<T>> Div<T> for Array<T, N>
where
    T: Div<Output = T> + Copy + Default,
{
    type Output = Array<T, N>;

    fn div(self, other: T) -> Array<T, N> {
        let mut data = GenericArray::default();
        let mut self_iter = self.data.into_iter();

        for elem in data.iter_mut() {
            if let Some(a) = self_iter.next() {
                *elem = a / other;
            }
        }
        Array { data }
    }
}

/// Divides by a f32 each component of a Array<f32,N>.
/// Note that this is less generic than the other way arround for now
impl<N: ArrayLength<f32>> Div<Array<f32, N>> for f32 {
    type Output = Array<f32, N>;

    fn div(self, other: Array<f32, N>) -> Array<f32, N> {
        let mut data = GenericArray::default();
        let mut other_iter = other.data.into_iter();

        for elem in data.iter_mut() {
            if let Some(a) = other_iter.next() {
                *elem = self / a
            }
        }
        Array { data }
    }
}

/// Divides by a f64 each component of a Array<f64,N>.
/// Note that this is less generic than the other way arround for now
impl<N: ArrayLength<f64>> Div<Array<f64, N>> for f64 {
    type Output = Array<f64, N>;

    fn div(self, other: Array<f64, N>) -> Array<f64, N> {
        let mut data = GenericArray::default();
        let mut other_iter = other.data.into_iter();

        for elem in data.iter_mut() {
            if let Some(a) = other_iter.next() {
                *elem = self / a
            }
        }
        Array { data }
    }
}

/// Divides by a i32 each component of a Array<i32,N>.
/// Note that this is less generic than the other way arround for now
impl<N: ArrayLength<i32>> Div<Array<i32, N>> for i32 {
    type Output = Array<i32, N>;

    fn div(self, other: Array<i32, N>) -> Array<i32, N> {
        let mut data = GenericArray::default();
        let mut other_iter = other.data.into_iter();

        for elem in data.iter_mut() {
            if let Some(a) = other_iter.next() {
                *elem = self / a
            }
        }
        Array { data }
    }
}

/// Divides by a i64 each component of a Array<i64,N>.
/// Note that this is less generic than the other way arround for now
impl<N: ArrayLength<i64>> Div<Array<i64, N>> for i64 {
    type Output = Array<i64, N>;

    fn div(self, other: Array<i64, N>) -> Array<i64, N> {
        let mut data = GenericArray::default();
        let mut other_iter = other.data.into_iter();

        for elem in data.iter_mut() {
            if let Some(a) = other_iter.next() {
                *elem = self / a
            }
        }
        Array { data }
    }
}

/// Divides a Array<T,N> by T (mutable assign)
impl<T, N: ArrayLength<T>> DivAssign<T> for Array<T, N>
where
    T: DivAssign + Copy,
{
    fn div_assign(&mut self, value: T) {
        self.data[0] /= value;
        self.data[1] /= value;
        self.data[2] /= value;
    }
}

impl<T, N> Neg for Array<T, N>
where
    T: Neg<Output = T> + Copy + Default,
    N: ArrayLength<T>,
{
    type Output = Array<T, N>;

    fn neg(self) -> Array<T, N> {
        let mut data = GenericArray::default();
        let mut self_iter = self.data.into_iter();

        for elem in data.iter_mut() {
            if let Some(a) = self_iter.next() {
                *elem = -a;
            }
        }
        Array { data }
    }
}

//////////// Implementations for Array<T, U2> /////////////////////////////////////////////

impl<T> From<[T; 2]> for Array<T, U2>
where
    T: Default,
{
    fn from(array: [T; 2]) -> Array<T, U2> {
        let mut data = GenericArray::default();
        for (elem, content) in IntoIter::new(array).zip(data.iter_mut()) {
            *content = elem;
        }
        Array { data }
    }
}

impl<T> From<T> for Array<T, U2>
where
    T: Default + Clone,
{
    fn from(value: T) -> Array<T, U2> {
        let mut data = GenericArray::default();
        for content in data.iter_mut() {
            *content = value.clone();
        }
        Array { data }
    }
}

impl<T> Array<T, U2>
where
    T: Default + Clone,
{
    // Constructs a new Array with values x,y,z
    pub fn new(x: T, y: T) -> Array<T, U2> {
        let mut data = GenericArray::default();
        data[0] = x;
        data[1] = y;

        Array { data }
    }

    pub fn zero() -> Array<T, U2> {
        Array {
            data: GenericArray::default(),
        }
    }

    // x component accessor
    pub fn x(&self) -> &T {
        &self.data[0]
    }

    // y component accessor
    pub fn y(&self) -> &T {
        &self.data[1]
    }

    // r component accessor
    pub fn u(&self) -> &T {
        &self.data[0]
    }

    // g component accessor
    pub fn v(&self) -> &T {
        &self.data[1]
    }
}

//////////// Implementations for Array<T, U3> /////////////////////////////////////////////

impl<T> From<[T; 3]> for Array<T, U3>
where
    T: Default,
{
    fn from(array: [T; 3]) -> Array<T, U3> {
        let mut data = GenericArray::default();
        for (elem, content) in IntoIter::new(array).zip(data.iter_mut()) {
            *content = elem;
        }
        Array { data }
    }
}

impl<T> From<T> for Array<T, U3>
where
    T: Default + Clone,
{
    fn from(value: T) -> Array<T, U3> {
        let mut data = GenericArray::default();
        for content in data.iter_mut() {
            *content = value.clone();
        }
        Array { data }
    }
}

impl<T> Array<T, U3>
where
    T: Default + Copy + Mul<Output = T> + Sub<Output = T>,
{
    // Constructs a new Array with values x,y,z
    pub fn new(x: T, y: T, z: T) -> Array<T, U3> {
        let mut data = GenericArray::default();
        data[0] = x;
        data[1] = y;
        data[2] = z;

        Array { data }
    }

    pub fn zero() -> Array<T, U3> {
        Array {
            data: GenericArray::default(),
        }
    }

    pub fn cross(&self, other: &Array<T, U3>) -> Array<T, U3> {
        let mut result: GenericArray<T, U3> = GenericArray::default();

        result[0] = self.data[1] * other.data[2] - self.data[2] * other.data[1];
        result[1] = self.data[2] * other.data[0] - self.data[0] * other.data[2];
        result[2] = self.data[0] * other.data[1] - self.data[1] * other.data[0];

        Array { data: result }
    }

    // x component accessor
    pub fn x(&self) -> &T {
        &self.data[0]
    }

    // y component accessor
    pub fn y(&self) -> &T {
        &self.data[1]
    }

    // z component accessor
    pub fn z(&self) -> &T {
        &self.data[2]
    }

    // r component accessor
    pub fn r(&self) -> &T {
        &self.data[0]
    }

    // g component accessor
    pub fn g(&self) -> &T {
        &self.data[1]
    }

    // b component accessor
    pub fn b(&self) -> &T {
        &self.data[2]
    }
}

//////////// Implementations for Array<T, U4> /////////////////////////////////////////////

impl<T> From<[T; 4]> for Array<T, U4>
where
    T: Default,
{
    fn from(array: [T; 4]) -> Array<T, U4> {
        let mut data = GenericArray::default();
        for (elem, content) in IntoIter::new(array).zip(data.iter_mut()) {
            *content = elem;
        }
        Array { data }
    }
}

impl<T> From<T> for Array<T, U4>
where
    T: Default + Clone,
{
    fn from(value: T) -> Array<T, U4> {
        let mut data = GenericArray::default();
        for content in data.iter_mut() {
            *content = value.clone();
        }
        Array { data }
    }
}

impl<T> Array<T, U4>
where
    T: Default + Clone,
{
    // Constructs a new Array with values x,y,z
    pub fn new(x: T, y: T, z: T, w: T) -> Array<T, U4> {
        let mut data = GenericArray::default();
        data[0] = x;
        data[1] = y;
        data[2] = z;
        data[3] = w;

        Array { data }
    }

    pub fn zero() -> Array<T, U4> {
        Array {
            data: GenericArray::default(),
        }
    }

    // x component accessor
    pub fn x(&self) -> &T {
        &self.data[0]
    }

    // y component accessor
    pub fn y(&self) -> &T {
        &self.data[1]
    }

    // z component accessor
    pub fn z(&self) -> &T {
        &self.data[2]
    }

    // z component accessor
    pub fn w(&self) -> &T {
        &self.data[3]
    }

    // r component accessor
    pub fn r(&self) -> &T {
        &self.data[0]
    }

    // g component accessor
    pub fn g(&self) -> &T {
        &self.data[1]
    }

    // b component accessor
    pub fn b(&self) -> &T {
        &self.data[2]
    }

    // b component accessor
    pub fn a(&self) -> &T {
        &self.data[3]
    }
}

//////////// Tests for Array /////////////////////////////////////////////

#[cfg(test)]
mod tests {
    use crate::core::array::Array;
    use crate::core::{Matrix2f, Vector2f, Vector3f, Vector3i, Vector4f};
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
    fn vector3f_mul() {
        let v1 = Vector3f::new(0.1, 0.2, 0.3);
        let v2 = Vector3f::new(0.1, 0.3, 0.1);
        let v3 = Vector3f::new(0.01, 0.06, 0.03);

        assert!((v1 * v2).all_close(&v3));

        let mut v1 = Vector3f::new(0.1, 0.2, 0.3);
        v1 *= 2.0;
        let v2 = Vector3f::new(0.2, 0.4, 0.6);
        assert!(v1.all_close(&v2));
    }

    #[test]
    fn vector3f_div() {
        let v1 = Vector3f::new(0.1, 0.2, 0.3);
        let v2 = Vector3f::new(2.0, 4.0, 3.0);
        let v3 = Vector3f::new(0.05, 0.05, 0.1);

        assert!((v1 / v2).all_close(&v3));

        let mut v1 = Vector3f::new(0.1, 0.2, 0.3);
        v1 /= 2.0;
        let v2 = Vector3f::new(0.05, 0.1, 0.15);
        assert_eq!(v1, v2);
    }

    #[test]
    fn vector3f_sub() {
        let v1 = Vector3f::new(0.1, 0.2, 0.3);
        let v2 = Vector3f::new(0.1, 0.3, 0.1);
        let v3 = Vector3f::new(0.0, -0.1, 0.2);

        assert!((v1 - v2).all_close(&v3));

        let v1 = Vector3f::new(0.1, 0.2, 0.1);
        let v2 = Vector3f::new(-0.1, -0.3, -0.1);
        let v3 = Vector3f::new(0.2, 0.5, 0.2);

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

        let mut v1 = Vector3f::new(0.1, 0.2, 0.3);
        let v3 = Vector3f::new(-0.1, 0.0, 0.1);
        v1 -= 0.2;
        assert!(v1.all_close(&v3));
    }

    #[test]
    fn vector3f_neg() {
        let mut v1 = Vector3f::new(0.1, 0.2, 0.3);
        v1 = -v1;
        let v2 = Vector3f::new(-0.1, -0.2, -0.3);
        assert!(v1.all_close(&v2));
    }

    #[test]
    fn vector3f_cross() {
        let v1 = Vector3f::from([1.2, 2.3, 1.5]);
        let v2 = Vector3f::from([-0.1, 0.3, -2.4]);
        let res = Vector3f::from([-5.97, 2.73, 0.59]);

        assert!((v1.cross(&v2)).all_close(&res));
        println!("{} x {} = {}", v1, v2, v1.cross(&v2));
    }

    #[test]
    fn vector3f_dot() {
        let v1 = Vector3f::from([1.2, 2.3, 1.5]);
        let v2 = Vector3f::from([-0.1, 0.3, -2.4]);
        let res = -3.03;

        // little conversion to vector to check with all_close
        assert!(Vector3f::from(v1.dot(&v2)).all_close(&Vector3f::from(res)));

        println!("{} dot {} = {}", v1, v2, v1.dot(&v2));
    }

    #[test]
    fn vector_construction() {
        let vec1 = Vector2f::from([0.1, 0.2]);
        let vec2 = Vector2f::from(0.5);
        let vec3 = Vector2f::zero();

        println!("{}\n{}\n{}", vec1, vec2, vec3);

        let vec4 = Vector3f::from([0.1, 0.2, 0.3]);
        let vec5 = Vector3f::from(0.5);
        let vec6 = Vector3f::zero();

        println!("{}\n{}\n{}", vec4, vec5, vec6);

        let vec4 = Vector4f::from([0.1, 0.2, 0.3, 0.4]);
        let vec5 = Vector4f::from(0.5);
        let vec6 = Vector4f::zero();

        println!("{}\n{}\n{}", vec4, vec5, vec6);

        let m1 = Matrix2f::from([Vector2f::from([1.1, 1.2]), Vector2f::from([0.1, 0.1])]);
        let m2 = Matrix2f::from([Vector2f::from([-1.1, 0.2]), Vector2f::from([0.3, 0.2])]);

        println!("{} + {} = {}", m1.clone(), m2.clone(), m1 + m2);

        let v = Vector3f(0.0, 0.0, 1.0);

        println!("{}", v);
    }

    #[test]
    fn test_iter() {
        let test = Vector3f::from([1.0, 2.0, 3.0]);
        let mut test2 = Vector3f::from(1.0f32);

        println!("{}", test2);

        for (&original_elem, target_elem) in test.iter().zip(test2.iter_mut()) {
            *target_elem = original_elem;
        }
        println!("{} {}", test, test2);
    }
}
