use generic_array::typenum::{U2, U3, U4};
use generic_array::{ArrayLength, GenericArray};

use num::Float;
use num::Num;
use std::default::Default;
use std::fmt::Display;
use std::ops::{
    Add, AddAssign, Deref, DerefMut, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign,
};

#[derive(Debug, Default, PartialEq, Clone)]
pub struct Array<T, N: ArrayLength<T>> {
    data: GenericArray<T, N>,
}
/// Generally T + Array<T, N> is not supported so we introduce a newtypes Scalar
/// To have Scalar<T> + Array<T,N>

#[derive(Clone)]
pub struct Scalar<T>(pub T);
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

impl<T, N: ArrayLength<T>> Deref for Array<T, N> {
    type Target = GenericArray<T, N>;

    fn deref(&self) -> &Self::Target {
        &self.data
    }
}

impl<T, N: ArrayLength<T>> DerefMut for Array<T, N> {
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

impl<T, N> Array<T, N>
where
    T: Float,
    N: ArrayLength<T>,
{
    pub fn all_close(&self, other: &Array<T, N>) -> bool {
        // check if close x components
        for (&a, &b) in self.data.iter().zip(other.data.iter()) {
            let abs_a = a.abs();
            let abs_b = b.abs();
            let diff = (a - b).abs();

            let near = {
                let zero = Float::neg_zero();
                if (b < zero && zero < a) || (a < zero && zero < b) {
                    // different signs
                    false
                } else if a == b {
                    // shortcut, handles infinities
                    true
                } else if a.is_zero() || b.is_zero() || (abs_a + abs_b < Float::min_value()) {
                    // a or b is zero or both are extremely close to it
                    // relative error is less meaningful here
                    let eps_val: T = Float::epsilon();
                    diff < (eps_val * Float::min_value())
                } else {
                    // use relative error
                    let max_val: T = Float::max_value();
                    diff / max_val.min(abs_a + abs_b) < Float::epsilon()
                }
            };

            if !near {
                return false;
            }
        }
        true
    }
}

// Broadcast all_close
impl<T, N> Array<Array<T, N>, N>
where
    T: Float,
    N: ArrayLength<Array<T, N>> + ArrayLength<T>,
{
    pub fn all_close(&self, other: &Array<Array<T, N>, N>) -> bool {
        let all_close = self
            .iter()
            .zip(other.iter())
            .fold(true, |close, (a, b)| close && a.all_close(b));
        all_close
    }
}

/// ## Addition operators for Array<T,N>
/// for unsafe refer to https://stackoverflow.com/questions/49348654/method-for-safely-moving-all-elements-out-of-a-generic-array-into-a-tuple-with-m

/// Array<T,N> + Array<T,N> , N.B: no Clone trait is needed in this case
impl<T, N> Add for Array<T, N>
where
    T: Add<Output = T> + Default,
    N: ArrayLength<T>,
{
    type Output = Self;

    fn add(self, other: Array<T, N>) -> Self::Output {
        let mut new_array: Array<T, N> = Array::zero();
        new_array
            .iter_mut()
            .zip(self.data.into_iter().zip(other.data.into_iter()))
            .for_each(|(res, (a, b))| *res = a + b);
        new_array
    }
}

/// &Array<T,N> + &Array<T,N>
impl<'a, 'b, T, N> Add<&'b Array<T, N>> for &'a Array<T, N>
where
    T: Add<Output = T> + Default + Clone,
    N: ArrayLength<T>,
{
    type Output = Array<T, N>;

    #[inline]
    fn add(self, other: &'b Array<T, N>) -> Self::Output {
        self.clone() + other.clone()
    }
}

/// &Array<T,N> + Array<T,N>
impl<T, N> Add<Array<T, N>> for &Array<T, N>
where
    T: Add<Output = T> + Default + Clone,
    N: ArrayLength<T>,
{
    type Output = Array<T, N>;

    #[inline]
    fn add(self, other: Array<T, N>) -> Self::Output {
        self.clone() + other
    }
}

/// Array<T,N> + &Array<T,N>
impl<T, N> Add<&Array<T, N>> for Array<T, N>
where
    T: Add<Output = T> + Default + Clone,
    N: ArrayLength<T>,
{
    type Output = Self;

    #[inline]
    fn add(self, other: &Array<T, N>) -> Self::Output {
        self + other.clone()
    }
}

/// Array<T,N> += Array<T,N>
impl<T, N> AddAssign for Array<T, N>
where
    T: AddAssign + Clone,
    N: ArrayLength<T>,
{
    fn add_assign(&mut self, other: Array<T, N>) {
        self.iter_mut()
            .zip(other.data.into_iter())
<<<<<<< HEAD
            .for_each(|(res, a)| *res += a);
=======
            .for_each(|(a, b)| *a += b);
>>>>>>> upstream/master
    }
}

/// Array<T,N> += &Array<T,N>
impl<T, N> AddAssign<&Array<T, N>> for Array<T, N>
where
    T: AddAssign + Clone,
    N: ArrayLength<T>,
{
    #[inline]
    fn add_assign(&mut self, other: &Array<T, N>) {
        *self += other.clone()
    }
}

/// &Array<T,N> += Array<T,N>
impl<T, N> AddAssign<Array<T, N>> for &Array<T, N>
where
    T: AddAssign + Clone,
    N: ArrayLength<T>,
{
    fn add_assign(&mut self, other: Array<T, N>) {
        self.clone()
            .iter_mut()
            .zip(other.data.into_iter())
            .for_each(|(a, b)| *a += b);
    }
}

/// &Array<T,N> += &Array<T,N>
impl<T, N> AddAssign<&Array<T, N>> for &Array<T, N>
where
    T: AddAssign + Clone,
    N: ArrayLength<T>,
{
    #[inline]
    fn add_assign(&mut self, other: &Array<T, N>) {
        *self += other.clone()
    }
}

/// ## Subtraction operators for Array<T,N>

/// Array<T,N> - Array<T,N> , N.B: no Clone trait is needed in this case
impl<T, N> Sub for Array<T, N>
where
    T: Sub<Output = T> + Default,
    N: ArrayLength<T>,
{
    type Output = Self;

    fn sub(self, other: Array<T, N>) -> Self::Output {
        let mut new_array: Array<T, N> = Array::zero();
<<<<<<< HEAD
        // this should be changed for IntoIter::new eventually
=======
>>>>>>> upstream/master
        new_array
            .iter_mut()
            .zip(self.data.into_iter().zip(other.data.into_iter()))
            .for_each(|(res, (a, b))| *res = a - b);
        new_array
    }
}

/// &Array<T,N> - &Array<T,N>
impl<'a, 'b, T, N> Sub<&'b Array<T, N>> for &'a Array<T, N>
where
    T: Sub<Output = T> + Default + Clone,
    N: ArrayLength<T>,
{
    type Output = Array<T, N>;

    #[inline]
    fn sub(self, other: &'b Array<T, N>) -> Self::Output {
        self.clone() - other.clone()
    }
}

/// &Array<T,N> - Array<T,N>
impl<T, N> Sub<Array<T, N>> for &Array<T, N>
where
    T: Sub<Output = T> + Default + Clone,
    N: ArrayLength<T>,
{
    type Output = Array<T, N>;

    #[inline]
    fn sub(self, other: Array<T, N>) -> Self::Output {
        self.clone() - other
    }
}

/// Array<T,N> - &Array<T,N>
impl<T, N> Sub<&Array<T, N>> for Array<T, N>
where
    T: Sub<Output = T> + Default + Clone,
    N: ArrayLength<T>,
{
    type Output = Self;

    #[inline]
    fn sub(self, other: &Array<T, N>) -> Self::Output {
        self - other.clone()
    }
}

/// Array<T,N> -= Array<T,N>
impl<T, N> SubAssign for Array<T, N>
where
    T: SubAssign + Clone,
    N: ArrayLength<T>,
{
    fn sub_assign(&mut self, other: Array<T, N>) {
        self.iter_mut()
            .zip(other.data.into_iter())
<<<<<<< HEAD
            .for_each(|(res, a)| *res -= a);
=======
            .for_each(|(a, b)| *a -= b);
>>>>>>> upstream/master
    }
}

/// Array<T,N> -= &Array<T,N>
impl<T, N> SubAssign<&Array<T, N>> for Array<T, N>
where
    T: SubAssign + Clone,
    N: ArrayLength<T>,
{
    #[inline]
    fn sub_assign(&mut self, other: &Array<T, N>) {
        *self -= other.clone()
    }
}

/// ## Array<T,N> +*/- Scalar<T>  

///  Array<T, N> + Scalar<T> , broadcast
impl<T, N> Add<Scalar<T>> for Array<T, N>
where
    T: Add<Output = T> + Copy + Default,
    N: ArrayLength<T>,
{
    type Output = Array<T, N>;

    fn add(self, other: Scalar<T>) -> Array<T, N> {
        let mut new_array: Array<T, N> = Array::zero();
        new_array
            .iter_mut()
            .zip(self.data.into_iter())
            .for_each(|(res, a)| *res = a + other.0);
        new_array
    }
}

///  &Array<T, N> + Scalar<T> , broadcast
impl<T, N> Add<Scalar<T>> for &Array<T, N>
where
    T: Add<Output = T> + Copy + Default,
    N: ArrayLength<T>,
{
    type Output = Array<T, N>;

    fn add(self, other: Scalar<T>) -> Array<T, N> {
        self.clone() + other
    }
}

///  Array<T, N> - Scalar<T> , broadcast
impl<T, N> Sub<Scalar<T>> for Array<T, N>
where
    T: Sub<Output = T> + Copy + Default,
    N: ArrayLength<T>,
{
    type Output = Array<T, N>;

    fn sub(self, other: Scalar<T>) -> Array<T, N> {
        let mut new_array: Array<T, N> = Array::zero();
        new_array
            .iter_mut()
            .zip(self.data.into_iter())
            .for_each(|(res, a)| *res = a - other.0);
        new_array
    }
}

///  &Array<T, N> - Scalar<T> , broadcast
impl<T, N> Sub<Scalar<T>> for &Array<T, N>
where
    T: Sub<Output = T> + Copy + Default,
    N: ArrayLength<T>,
{
    type Output = Array<T, N>;

    fn sub(self, other: Scalar<T>) -> Array<T, N> {
        self.clone() - other
    }
}

///  Array<T, N> * Scalar<T> , broadcast
impl<T, N> Mul<Scalar<T>> for Array<T, N>
where
    T: Mul<Output = T> + Copy + Default,
    N: ArrayLength<T>,
{
    type Output = Array<T, N>;

    fn mul(self, other: Scalar<T>) -> Array<T, N> {
        let mut new_array: Array<T, N> = Array::zero();
        new_array
            .iter_mut()
            .zip(self.data.into_iter())
            .for_each(|(res, a)| *res = a * other.0);
        new_array
    }
}

///  &Array<T, N> * Scalar<T> , broadcast
impl<T, N> Mul<Scalar<T>> for &Array<T, N>
where
    T: Mul<Output = T> + Copy + Default,
    N: ArrayLength<T>,
{
    type Output = Array<T, N>;

    fn mul(self, other: Scalar<T>) -> Array<T, N> {
        self.clone() * other
    }
}

///  Array<T, N> / Scalar<T> , broadcast
impl<T, N> Div<Scalar<T>> for Array<T, N>
where
    T: Div<Output = T> + Copy + Default,
    N: ArrayLength<T>,
{
    type Output = Array<T, N>;

    fn div(self, other: Scalar<T>) -> Array<T, N> {
        let mut new_array: Array<T, N> = Array::zero();
        new_array
            .iter_mut()
            .zip(self.data.into_iter())
            .for_each(|(res, a)| *res = a / other.0);
        new_array
    }
}

///  &Array<T, N> / Scalar<T> , broadcast
impl<T, N> Div<Scalar<T>> for &Array<T, N>
where
    T: Div<Output = T> + Copy + Default,
    N: ArrayLength<T>,
{
    type Output = Array<T, N>;

    fn div(self, other: Scalar<T>) -> Array<T, N> {
        self.clone() / other
    }
}

/// ## Array<T,N> +*/-  Array<Array<T,N>,N>

///  Array<Array<T, N>, N> + Array<T, N> // broadcasting operation
impl<T, N> Add<Array<T, N>> for Array<Array<T, N>, N>
where
    T: Add<Output = T> + Default + Clone,
    N: ArrayLength<Array<T, N>> + ArrayLength<T>,
{
    type Output = Self;

    fn add(self, other: Array<T, N>) -> Self::Output {
        let mut new_array = Array::zero();
        new_array
            .data
            .iter_mut()
            .zip(self.data.into_iter())
            .for_each(|(res, a)| *res = a + other.clone());
        new_array
    }
}

/// &Array<Array<T, N>, N> + Array<T, N> // broadcasting operation
impl<T, N> Add<Array<T, N>> for &Array<Array<T, N>, N>
where
    T: Add<Output = T> + Default + Clone,
    N: ArrayLength<Array<T, N>> + ArrayLength<T>,
{
    type Output = Array<Array<T, N>, N>;

    fn add(self, other: Array<T, N>) -> Self::Output {
        self.clone() + other
    }
}

/// Array<Array<T, N>, N> + &Array<T, N> // broadcasting operation
impl<T, N> Add<&Array<T, N>> for Array<Array<T, N>, N>
where
    T: Add<Output = T> + Default + Clone,
    N: ArrayLength<Array<T, N>> + ArrayLength<T>,
{
    type Output = Array<Array<T, N>, N>;

    fn add(self, other: &Array<T, N>) -> Array<Array<T, N>, N> {
        self + other.clone()
    }
}

/// &Array<Array<T, N>, N> + &Array<T, N> // broadcasting operation
impl<T, N> Add<&Array<T, N>> for &Array<Array<T, N>, N>
where
    T: Add<Output = T> + Default + Clone,
    N: ArrayLength<Array<T, N>> + ArrayLength<T>,
{
    type Output = Array<Array<T, N>, N>;

    fn add(self, other: &Array<T, N>) -> Array<Array<T, N>, N> {
        self.clone() + other.clone()
    }
}

/// ## Scalar<T> +* Array<T,N>

// Scalar<T> + Array<T,N>
impl<T, N> Add<Array<T, N>> for Scalar<T>
where
    T: Default + Add<Output = T> + Copy,
    N: ArrayLength<T>,
{
    type Output = Array<T, N>;

    fn add(self, other: Array<T, N>) -> Array<T, N> {
        let mut new_array: Array<T, N> = Array::zero();
        new_array
            .iter_mut()
            .zip(other.data.into_iter())
            .for_each(|(res, b)| *res = self.0 + b);
        new_array
    }
}

// Scalar<T> + &Array<T,N>
impl<T, N> Add<&Array<T, N>> for Scalar<T>
where
    T: Default + Add<Output = T> + Copy,
    N: ArrayLength<T>,
{
    type Output = Array<T, N>;

    fn add(self, other: &Array<T, N>) -> Array<T, N> {
        self + other.clone()
    }
}

// &Scalar<T> + Array<T,N>
impl<T, N> Add<Array<T, N>> for &Scalar<T>
where
    T: Default + Add<Output = T> + Copy,
    N: ArrayLength<T>,
{
    type Output = Array<T, N>;

    fn add(self, other: Array<T, N>) -> Array<T, N> {
        self.clone() + other
    }
}

// &Scalar<T> + &Array<T,N>
impl<T, N> Add<&Array<T, N>> for &Scalar<T>
where
    T: Default + Add<Output = T> + Copy,
    N: ArrayLength<T>,
{
    type Output = Array<T, N>;

    fn add(self, other: &Array<T, N>) -> Array<T, N> {
        self.clone() + other.clone()
    }
}

// Scalar<T> * Array<T,N>
impl<T, N> Mul<Array<T, N>> for Scalar<T>
where
    T: Default + Mul<Output = T> + Copy,
    N: ArrayLength<T>,
{
    type Output = Array<T, N>;

    fn mul(self, other: Array<T, N>) -> Array<T, N> {
        let mut new_array: Array<T, N> = Array::zero();
        new_array
            .iter_mut()
            .zip(other.data.into_iter())
            .for_each(|(res, b)| *res = self.0 * b);
        new_array
    }
}

// Scalar<T> * &Array<T,N>
impl<T, N> Mul<&Array<T, N>> for Scalar<T>
where
    T: Default + Mul<Output = T> + Copy,
    N: ArrayLength<T>,
{
    type Output = Array<T, N>;

    fn mul(self, other: &Array<T, N>) -> Array<T, N> {
        self * other.clone()
    }
}

<<<<<<< HEAD
=======
// &Scalar<T> * Array<T,N>
impl<T, N> Mul<Array<T, N>> for &Scalar<T>
where
    T: Default + Mul<Output = T> + Copy,
    N: ArrayLength<T>,
{
    type Output = Array<T, N>;

    fn mul(self, other: Array<T, N>) -> Array<T, N> {
        self.clone() * other
    }
}

// &Scalar<T> + &Array<T,N>
impl<T, N> Mul<&Array<T, N>> for &Scalar<T>
where
    T: Default + Mul<Output = T> + Copy,
    N: ArrayLength<T>,
{
    type Output = Array<T, N>;

    fn mul(self, other: &Array<T, N>) -> Array<T, N> {
        self.clone() * other.clone()
    }
}

/// ## &/ Array<T,N> +-*/=  &/ Scalar<T>

>>>>>>> upstream/master
//  Array<T,N> += Scalar<T>
impl<T, N> AddAssign<Scalar<T>> for Array<T, N>
where
    T: AddAssign + Copy,
    N: ArrayLength<T>,
{
    fn add_assign(&mut self, other: Scalar<T>) {
        self.iter_mut().for_each(|res| *res += other.0)
    }
}

//  Array<T,N> += &Scalar<T>
impl<T, N> AddAssign<&Scalar<T>> for Array<T, N>
where
    T: AddAssign + Copy,
    N: ArrayLength<T>,
{
    fn add_assign(&mut self, other: &Scalar<T>) {
        *self += other.clone()
    }
}

//  Array<T,N> -= Scalar<T>
impl<T, N> SubAssign<Scalar<T>> for Array<T, N>
where
    T: SubAssign + Copy,
    N: ArrayLength<T>,
{
    fn sub_assign(&mut self, other: Scalar<T>) {
        self.iter_mut().for_each(|res| *res -= other.0)
    }
}

//  Array<T,N> -= &Scalar<T>
impl<T, N> SubAssign<&Scalar<T>> for Array<T, N>
where
    T: SubAssign + Copy,
    N: ArrayLength<T>,
{
    fn sub_assign(&mut self, other: &Scalar<T>) {
        *self -= other.clone()
    }
}

//  Array<T,N> *= Scalar<T>
//  we assume a primitive type T this just copy and bound T with Copy
impl<T, N> MulAssign<Scalar<T>> for Array<T, N>
where
    T: MulAssign + Copy,
    N: ArrayLength<T>,
{
    fn mul_assign(&mut self, other: Scalar<T>) {
        self.iter_mut().for_each(|res| *res *= other.0)
    }
}

//  Array<T,N> *= &Scalar<T>
impl<T, N> MulAssign<&Scalar<T>> for Array<T, N>
where
    T: MulAssign + Copy,
    N: ArrayLength<T>,
{
    fn mul_assign(&mut self, other: &Scalar<T>) {
        *self *= other.clone()
    }
}

//  Array<T,N> /= Scalar<T>
impl<T, N> DivAssign<Scalar<T>> for Array<T, N>
where
    T: DivAssign + Copy,
    N: ArrayLength<T>,
{
    fn div_assign(&mut self, other: Scalar<T>) {
        self.iter_mut().for_each(|res| *res /= other.0)
    }
}

//  Array<T,N> /= &Scalar<T>
impl<T, N> DivAssign<&Scalar<T>> for Array<T, N>
where
    T: DivAssign + Copy,
    N: ArrayLength<T>,
{
    fn div_assign(&mut self, other: &Scalar<T>) {
        *self /= other.clone()
    }
}

//  -Array<T,N>
impl<T, N> Neg for Array<T, N>
where
    T: Neg<Output = T> + Default,
    N: ArrayLength<T>,
{
    type Output = Array<T, N>;

    fn neg(self) -> Array<T, N> {
        let mut new_array: Array<T, N> = Array::zero();
        new_array
            .iter_mut()
            .zip(self.data.into_iter())
            .for_each(|(res, a)| *res = -a);
        new_array
    }
}

//  -&Array<T,N>
impl<T, N> Neg for &Array<T, N>
where
    T: Neg<Output = T> + Default + Clone,
    N: ArrayLength<T>,
{
    type Output = Array<T, N>;

    fn neg(self) -> Array<T, N> {
        -self.clone()
    }
}

//////////// Implementations for Array<T, N> /////////////////////////////////////////////
impl<T, N> Array<T, N>
where
    T: Default,
    N: ArrayLength<T>,
{
    pub fn zero() -> Array<T, N> {
        Array {
            data: GenericArray::default(),
        }
    }
}

impl<T, N> Array<T, N>
where
    T: Default + Clone,
    N: ArrayLength<T>,
{
    pub fn from(array: &[T]) -> Array<T, N> {
        Array {
            data: GenericArray::clone_from_slice(array),
        }
    }
}

impl<T, N> Array<Array<T, N>, N>
where
    T: Default + Clone,
    N: ArrayLength<T> + ArrayLength<Array<T, N>>,
{
    pub fn from_matrix(array: &[&[T]]) -> Array<Array<T, N>, N> {
        let mut new_array: Array<Array<T, N>, N> = Array::zero();
        new_array
            .iter_mut()
            .zip(array)
            .for_each(|(inner, &array_inner)| {
                *inner = Array {
                    data: GenericArray::clone_from_slice(array_inner),
                }
            });
        new_array
    }
}

impl<T, N> Array<T, N>
where
    T: Default + Add<Output = T> + Copy,
    N: ArrayLength<T>,
{
    pub fn fill(value: T) -> Array<T, N> {
        Array {
            data: GenericArray::default(),
        } + Scalar(value)
    }
}
//////////// Implementations for Array<T, N> where T is a Scalar ////////////////////////////

impl<T, N> Array<T, N>
where
    T: Default + Num + AddAssign + Copy,
    N: ArrayLength<T>,
{
    pub fn sum(&self) -> T {
        self.iter().fold(T::zero(), |sum, &elem| sum + elem)
    }
}

impl<T, N> Array<T, N>
where
    T: Default + Float + AddAssign + DivAssign,
    N: ArrayLength<T>,
{
    pub fn norm_squared(&self) -> T {
        self.iter()
            .fold(T::zero(), |norm_squared, &elem| norm_squared + elem * elem)
    }

    /// Returns the norm of this vector
    pub fn norm(&self) -> T {
        Float::sqrt(self.norm_squared())
    }

    /// Returns the mean of this vector
    pub fn mean(&self) -> T {
        self.sum() / T::from(self.len()).unwrap()
    }

    /// Retruns a new normalized vector
    pub fn normalized(&self) -> Array<T, N> {
        self.clone() / Scalar(self.norm())
    }

    /// Normalizes the vector
    pub fn normalize(&mut self) {
        *self /= Scalar(self.norm());
    }
}

//////////// Implementations for Array<T, U2> /////////////////////////////////////////////

impl<T> Array<T, U2>
where
    T: Default + Copy,
{
    // Constructs a new Array with values x,y
    pub fn new(x: T, y: T) -> Array<T, U2> {
        Array::from(&[x, y])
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

impl<T> Array<T, U3>
where
    T: Default + Copy + Mul<Output = T> + Sub<Output = T>,
{
    pub fn cross(&self, other: &Array<T, U3>) -> Array<T, U3> {
        Array::from(&[
            self.data[1] * other.data[2] - self.data[2] * other.data[1],
            self.data[2] * other.data[0] - self.data[0] * other.data[2],
            self.data[0] * other.data[1] - self.data[1] * other.data[0],
        ])
    }
}

impl<T> Array<T, U3>
where
    T: Default + Copy,
{
    // Constructs a new Array with values x,y,z
    pub fn new(x: T, y: T, z: T) -> Array<T, U3> {
        Array::from(&[x, y, z])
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

impl<T> Array<T, U4>
where
    T: Default + Clone,
{
    // Constructs a new Array with values x,y,z,w
    pub fn new(x: T, y: T, z: T, w: T) -> Array<T, U4> {
        Array::from(&[x, y, z, w])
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
    use crate::core::array::Scalar;
    use crate::core::*;

    #[test]
    fn vector3f_add() {
        // vector + vector
        let v1 = Vector3f::new(0.1, 0.2, 0.3);
        let v2 = Vector3f::new(0.1, 0.3, 0.1);
        let v3 = Vector3f::new(0.2, 0.5, 0.4);

        assert_eq!(v3, v1 + v2);

        // vector + T (mutable)
        let mut v1 = Vector3f::new(0.1, 0.2, 0.3);
        v1 += Scalar(0.2);
        let v2 = Vector3f::new(0.3, 0.4, 0.5);
        assert_eq!(v1, v2);

        // Scalar<T> + Array<T,N> (moved)
        let v1 = Scalar(0.2) + Vector3f::new(0.1, 0.2, 0.3);
        let v1_bis = Vector3f::new(0.1, 0.2, 0.3) + Scalar(0.2);
        let v2 = Vector3f::new(0.3, 0.4, 0.5);
        assert_eq!(v1, v2);
        assert_eq!(v1_bis, v2);

        let v1 = Vector3f::new(0.1, 0.2, 0.3);
        let v3 = Vector3f::new(0.3, 0.4, 0.5);
        let res = Scalar(0.2) + &v1;
        assert!(res.all_close(&v3));

        let v1 = Vector3f::new(0.1, 0.2, 0.3);
        let v3 = Vector3f::new(0.3, 0.4, 0.5);
        let res = &Scalar(0.2) + v1;
        assert!(res.all_close(&v3));

        let v1 = Vector3f::new(0.1, 0.2, 0.3);
        let v3 = Vector3f::new(0.3, 0.4, 0.5);
        let res = Scalar(0.2) + &v1;
        assert!(res.all_close(&v3));

        let v1 = Vector3f::new(0.1, 0.2, 0.3);
        let v3 = Vector3f::new(0.3, 0.4, 0.5);
        let res = &Scalar(0.2) + &v1;
        assert!(res.all_close(&v3));
    }

    #[test]
    fn vector3f_mul() {
        let mut v1 = Vector3f::new(0.1, 0.2, 0.3);
        v1 *= Scalar(2.0);
        let v2 = Vector3f::new(0.2, 0.4, 0.6);
        assert!(v1.all_close(&v2));

        // Scalar<T> * Array<T,N> (moved)
        let v1 = Scalar(2.0) * Vector3f::new(0.1, 0.2, 0.3);
        let v2 = Vector3f::new(0.2, 0.4, 0.6);
        assert!(v1.all_close(&v2));

        // Array<T,N> * Scalar<T>  (moved)
        let v1 = Vector3f::new(0.1, 0.2, 0.3) * Scalar(2.0);
        let v2 = Vector3f::new(0.2, 0.4, 0.6);
        assert!(v1.all_close(&v2));

        let v1 = Vector3f::new(0.1, 0.2, 0.3);
        let v3 = Vector3f::new(0.2, 0.4, 0.6);
        let res = Scalar(2.0) * v1;
        assert!(res.all_close(&v3));

        let v1 = Vector3f::new(0.1, 0.2, 0.3);
        let v3 = Vector3f::new(0.2, 0.4, 0.6);
        let res = Scalar(2.0) * &v1;
        assert!(res.all_close(&v3));

        let v1 = Vector3f::new(0.1, 0.2, 0.3);
        let v3 = Vector3f::new(0.2, 0.4, 0.6);
        let res = &Scalar(2.0) * v1;
        assert!(res.all_close(&v3));

        let v1 = Vector3f::new(0.1, 0.2, 0.3);
        let v3 = Vector3f::new(0.2, 0.4, 0.6);
        let res = &Scalar(2.0) * &v1;
        assert!(res.all_close(&v3));
    }

    #[test]
    fn vector3f_div() {
        let mut v1 = Vector3f::new(0.1, 0.2, 0.3);
        v1 /= Scalar(2.0);
        let v2 = Vector3f::new(0.05, 0.1, 0.15);
        assert_eq!(v1, v2);

        // Scalar<T> + Array<T,N> (moved)
        let v1 = Vector3f::new(0.4, 0.8, 0.6) / Scalar(2.0);
        let v2 = Vector3f::new(0.2, 0.4, 0.3);
        assert!(v1.all_close(&v2));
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
        v1 -= Scalar(0.2);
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
        let v1 = Vector3f::from(&[1.2, 2.3, 1.5]);
        let v2 = Vector3f::from(&[-0.1, 0.3, -2.4]);
        let res = Vector3f::from(&[-5.97, 2.73, 0.59]);

        assert!((v1.cross(&v2)).all_close(&res));
        println!("{} x {} = {}", v1, v2, v1.cross(&v2));
    }

    #[test]
    fn vector3f_dot() {
        let v1 = Vector3f::from(&[1.2, 2.3, 1.5]);
        let v2 = Vector3f::from(&[-0.1, 0.3, -2.4]);
        let res = -3.03;

        // little conversion to vector to check with all_close
        assert!(Vector3f::fill(v1.dot(&v2)).all_close(&Vector3f::fill(res)));

        println!("{} dot {} = {}", v1, v2, v1.dot(&v2));
    }

    #[test]
    fn vector_construction() {
        let vec1 = Vector2f::from(&[0.1, 0.2]);
        let vec2 = Vector2f::fill(0.5);
        let vec3 = Vector2f::zero();

        println!("{}\n{}\n{}", vec1, vec2, vec3);

        let vec4 = Vector3f::from(&[0.1, 0.2, 0.3]);
        let vec5 = Vector3f::fill(0.5);
        let vec6 = Vector3f::zero();

        println!("{}\n{}\n{}", vec4, vec5, vec6);

        let vec4 = Vector4f::from(&[0.1, 0.2, 0.3, 0.4]);
        let vec5 = Vector4f::fill(0.5);
        let vec6 = Vector4f::zero();

        println!("{}\n{}\n{}", vec4, vec5, vec6);

        let m1 = Matrix2f::from(&[Vector2f::from(&[1.1, 1.2]), Vector2f::from(&[0.1, 0.1])]);
        let m2 = Matrix2f::from(&[Vector2f::from(&[-1.1, 0.2]), Vector2f::from(&[0.3, 0.2])]);

        println!("{} + {} = {}", m1.clone(), m2.clone(), m1 + m2);

        let v = Vector3f::new(0.0, 0.0, 1.0);

        println!("{}", v);
    }

    #[test]
    fn test_deref_with_iter() {
        let test = Vector3f::from(&[1.0, 2.0, 3.0]);
        let mut test2 = Vector3f::fill(1.0);

        println!("{}", test2);

        for (&original_elem, target_elem) in test.iter().zip(test2.iter_mut()) {
            *target_elem = original_elem;
        }
        println!("{} {}", test, test2);
    }

    #[test]
    fn move_variants() {
        let v1 = Vector3f::from(&[0.1, 0.2, 0.3]);
        let v2 = Vector3f::from(&[0.1, 0.2, 0.3]);
        let res = &v1 + &v2;

        println!("{} {} {}", v1, v2, res); // all ok v1 and v2 are copied

        let v1 = Vector3f::from(&[0.1, 0.2, 0.3]);
        let v2 = Vector3f::from(&[0.1, 0.2, 0.3]);
        let res = v1 + v2;

        // println!("{} {} {}", v1, v2, res); // Error: v1 and v2 moved don't exist anymore
        println!("{}", res);

        let v1 = Vector2f::from(&[0.1, -0.2]);
        let v2 = Vector2f::from(&[0.4, 0.1]);
        let m1 = Matrix2f::from(&[v1.clone(), v2.clone()]);

        let v3 = Vector2f::from(&[0.2, 0.1]);
        let v4 = Vector2f::from(&[-0.3, 0.5]);
        let m2 = Matrix2f::from(&[v3.clone(), v4.clone()]);

        // println!("{} {}", v1 , v2 , v3, v4); // Error: v1..v4 moved don't exist anymore
        let res = m1 + m2;
        println!("{}", res);
        //println!("{} {} {}", res, m1, m2); // Error: m1 and m2 moved don't exist anymore

        let v1 = Vector3f::from(&[0.1, 0.2, 0.3]);
        let v2 = Vector3f::from(&[0.1, 0.2, 0.3]);
        let res = &v1 + v2;

        // println!("{} {} {}", v1, v2, res); // Error: v2 moved doesn't exist anymore
        println!("{} {}", v1, res);

        let v1 = Vector3f::from(&[0.1, 0.2, 0.3]);
        let v2 = Vector3f::from(&[0.1, 0.2, 0.3]);
        let res = v1 + &v2;

        // println!("{} {} {}", v1, v2, res);  // Error: v1 moved doesn't exist anymore
        println!("{} {}", v2, res); // v2 is copied ok to reuse
    }

    #[test]
    fn broadcast() {
        let m1 = Matrix2f::from(&[Vector2f::from(&[0.1, -0.2]), Vector2f::from(&[0.4, 0.1])]);
        let v1 = Vector2f::from(&[0.1, -0.3]);
        let m3 = Matrix2f::from(&[Vector2f::from(&[0.2, -0.5]), Vector2f::from(&[0.5, -0.2])]);

        let res = m1 + v1;

        assert!(res.all_close(&m3));

        println!("{} {}", res, m3);

        let m1 = Matrix2f::from(&[Vector2f::from(&[0.1, -0.2]), Vector2f::from(&[0.4, 0.1])]);
        let v1 = Vector2f::from(&[0.1, -0.3]);
        let m3 = Matrix2f::from(&[Vector2f::from(&[0.2, -0.5]), Vector2f::from(&[0.5, -0.2])]);

        let res = &m1 + v1;

        assert!(res.all_close(&m3));

        println!("{} {}", res, m3);

        let m1 = Matrix2f::from(&[Vector2f::from(&[0.1, -0.2]), Vector2f::from(&[0.4, 0.1])]);
        let v1 = Vector2f::from(&[0.1, -0.3]);
        let m3 = Matrix2f::from(&[Vector2f::from(&[0.2, -0.5]), Vector2f::from(&[0.5, -0.2])]);

        let res = m1 + &v1;

        assert!(res.all_close(&m3));

        println!("{} {}", res, m3);

        let m1 = Matrix2f::from(&[Vector2f::from(&[0.1, -0.2]), Vector2f::from(&[0.4, 0.1])]);
        let v1 = Vector2f::from(&[0.1, -0.3]);
        let m3 = Matrix2f::from(&[Vector2f::from(&[0.2, -0.5]), Vector2f::from(&[0.5, -0.2])]);

        let res = &m1 + &v1;

        assert!(res.all_close(&m3));

        println!("{} {}", res, m3);
    }

    #[test]
    fn array_utilities() {
        let v1 = Vector3f::from(&[2.0, 1.0, 3.0]);

        assert_eq!(14.0, v1.norm_squared());
        assert_eq!(num::Float::sqrt(14.0), v1.norm());
        assert_eq!(6.0, v1.sum());

        let mut v1 = Vector3f::from(&[2.0, 1.0, 2.0]);
        let v2 = Vector3f::from(&[2.0 / 3.0, 1.0 / 3.0, 2.0 / 3.0]);

        assert!(v1.normalized().all_close(&v2));
        v1.normalize();
        assert!(v1.all_close(&v2));

        let v1 = Vector3f::from(&[1.0, 2.0, 3.0]);

        assert_eq!(v1.mean(), 2.0);
    }

    #[test]
    fn add_variants() {
        let sum = Vector3f::from(&[-0.1, 0.6, 0.5]);
        let mut v1 = Vector3f::from(&[0.2, 0.1, -0.5]);
        let v2 = Vector3f::from(&[-0.3, 0.5, 1.0]);

        // Test Add trait variants
        assert!(sum.all_close(&(v1.clone() + v2.clone())));
        assert!(sum.all_close(&(&v1 + &v2)));
        assert!(sum.all_close(&(v1.clone() + &v2)));
        assert!(sum.all_close(&(&v1 + v2.clone())));

        // Test AddAssign trait variants
        let mut v1_orig = v1.clone();
        v1 += v2.clone();
        assert!(sum.all_close(&v1));
        v1_orig += &v2;
        assert!(sum.all_close(&v1_orig));
    }

    #[test]
    fn from_slice() {
        let sum = Vector3f::from(&[-0.1, 0.6, 0.5]);
        let mut v1 = Vector3f::from(&[0.2, 0.1, -0.5]);
        let v3 = Vector3f::from(&[-0.3, 0.5, 1.0]);
        let v2 = Vector3f::from(v3.as_slice());

        // Test Add trait variants
        assert!(sum.all_close(&(v1.clone() + v2.clone())));
        assert!(sum.all_close(&(&v1 + &v2)));
        assert!(sum.all_close(&(v1.clone() + &v2)));
        assert!(sum.all_close(&(&v1 + v2.clone())));

        // Test AddAssign trait variants
        let mut v1_orig = v1.clone();
        v1 += v2.clone();
        assert!(sum.all_close(&v1));
        v1_orig += &v2;
        assert!(sum.all_close(&v1_orig));

        let m1 = Matrix2f::from_matrix(&[&[1.1, 1.2], &[0.1, 0.1]]);
        println!("{}", m1);
    }

    #[test]
    fn sub_variants() {
        let sum = Vector3f::from([0.5, -0.4, -1.5]);
        let mut v1 = Vector3f::from([0.2, 0.1, -0.5]);
        let v2 = Vector3f::from([-0.3, 0.5, 1.0]);

        // Test Add trait variants
        assert!(sum.all_close(&(v1.clone() - v2.clone())));
        assert!(sum.all_close(&(&v1 - &v2)));
        assert!(sum.all_close(&(v1.clone() - &v2)));
        assert!(sum.all_close(&(&v1 - v2.clone())));

        // Test AddAssign trait variants
        let mut v1_orig = v1.clone();
        v1 -= v2.clone();
        assert!(sum.all_close(&v1));
        v1_orig -= &v2;
        assert!(sum.all_close(&v1_orig));
    }
}
