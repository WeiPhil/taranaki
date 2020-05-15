use super::{array_broadcast_op, array_broadcast_opassign, Array, Scalar};
use generic_array::ArrayLength;
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Sub, SubAssign};

macro_rules! implement_op_exp {
    (commutative $imp:ident<$($explicit:ty),+> ($method:ident), $fun:ident) => {
        $(
            implement_op_exp!(__impl $imp<$explicit> ($method), $fun);
            implement_op_exp!(__impl commute $imp<$explicit> ($method));
            implement_op_exp!(__impl ref $imp<$explicit> ($method));
            implement_op_exp!(__impl commute ref $imp<$explicit> ($method));
        )+
    };
    ($imp:ident<$($explicit:ty),+> ($method:ident), $fun:ident) => {
        $(
            implement_op_exp!(__impl $imp<$explicit> ($method), $fun);
            implement_op_exp!(__impl ref $imp<$explicit> ($method));
        )+
    };
    (__impl $imp:ident<$explicit:ty> ($method:ident), $fun:ident) => {
        impl<N> $imp<$explicit> for Array<$explicit, N> where N: ArrayLength<$explicit> {
            type Output = Array<$explicit, N>;

            #[inline]
            fn $method(self, other: $explicit) -> Self::Output {
                $fun(self, other, $imp::$method)
            }
        }
    };
    (__impl ref $imp:ident<$explicit:ty> ($method:ident)) => {
        impl<N> $imp<$explicit> for &Array<$explicit, N> where N: ArrayLength<$explicit> {
            type Output = Array<$explicit, N>;

            #[inline]
            fn $method(self, other: $explicit) -> Self::Output {
                $imp::$method(self.clone(), other)
            }
        }
    };
    (__impl commute $imp:ident<$explicit:ty> ($method:ident)) => {
        impl<N> $imp<Array<$explicit, N>> for $explicit where N: ArrayLength<$explicit> {
            type Output = Array<$explicit, N>;

            #[inline]
            fn $method(self, other: Array<$explicit, N>) -> Self::Output {
                $imp::$method(other, self)
            }
        }
    };
    (__impl commute ref $imp:ident<$explicit:ty> ($method:ident)) => {
        impl<N> $imp<&Array<$explicit, N>> for $explicit where N: ArrayLength<$explicit> {
            type Output = Array<$explicit, N>;

            #[inline]
            fn $method(self, other: &Array<$explicit, N>) -> Self::Output {
                $imp::$method(self, other.clone())
            }
        }
    };
}

// Generate 1 implementation per explicit type
macro_rules! implement_opassign_exp {
    ($imp:ident<$($explicit:ty),+> ($method:ident), $fun:ident) => {
        $(
            impl<N> $imp<$explicit> for Array<$explicit, N> where N: ArrayLength<$explicit> {
                #[inline]
                fn $method(&mut self, other: $explicit) {
                    $fun(self, other, $imp::$method)
                }
            }
        )+
    };
}

#[inline]
fn array_broadcast_op_exp<T, N>(lhs: Array<T, N>, rhs: T, op: impl Fn(T, T) -> T) -> Array<T, N>
where
    T: Default + Clone,
    N: ArrayLength<T>,
{
    array_broadcast_op(lhs, Scalar(rhs), op)
}

#[inline]
fn array_broadcast_opassign_exp<T, N>(lhs: &mut Array<T, N>, rhs: T, op: impl Fn(&mut T, T))
where
    T: Clone,
    N: ArrayLength<T>,
{
    array_broadcast_opassign(lhs, Scalar(rhs), op);
}

implement_op_exp!(commutative Add<f32,f64,u32,u64,i32,i64> (add), array_broadcast_op_exp);
implement_opassign_exp!(
    AddAssign < f32,
    f64,
    u32,
    u64,
    i32,
    i64 > (add_assign),
    array_broadcast_opassign_exp
);
implement_op_exp!(
    Sub < f32,
    f64,
    u32,
    u64,
    i32,
    i64 > (sub),
    array_broadcast_op_exp
);
implement_opassign_exp!(
    SubAssign < f32,
    f64,
    u32,
    u64,
    i32,
    i64 > (sub_assign),
    array_broadcast_opassign_exp
);
implement_op_exp!(commutative Mul<f32,f64,u32,u64,i32,i64> (mul), array_broadcast_op_exp);
implement_opassign_exp!(
    MulAssign < f32,
    f64,
    u32,
    u64,
    i32,
    i64 > (mul_assign),
    array_broadcast_opassign_exp
);
implement_op_exp!(
    Div < f32,
    f64,
    u32,
    u64,
    i32,
    i64 > (div),
    array_broadcast_op_exp
);
implement_opassign_exp!(
    DivAssign < f32,
    f64,
    u32,
    u64,
    i32,
    i64 > (div_assign),
    array_broadcast_opassign_exp
);
