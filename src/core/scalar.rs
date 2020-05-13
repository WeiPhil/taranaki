use std::ops::Add;
use generic_array::ArrayLength;

use super::array::{Array, Scalar};

/// All passed types must implement Copy
macro_rules! scalar_specialization {
    ( Add $( $spec:ty ),+ ) => {
        $(
            impl<N> Add<$spec> for Array<$spec, N>
            where
                N: ArrayLength<$spec>,
            {
                type Output = Self;
                
                #[inline]
                fn add(self, other: $spec) -> Self::Output {
                    self + Scalar(other)
                }
            }

            impl<N> Add<$spec> for &Array<$spec, N>
            where
                N: ArrayLength<$spec>,
            {
                type Output = Array<$spec, N>;
                
                #[inline]
                fn add(self, other: $spec) -> Self::Output {
                    self.clone() + Scalar(other)
                }
            }

            impl<N> Add<Array<$spec, N>> for $spec
            where
                N: ArrayLength<$spec>,
            {
                type Output = Array<$spec, N>;

                #[inline]
                fn add(self, other: Array<$spec, N>) -> Self::Output {
                    other + Scalar(self)
                }
            }
        )+
    };
}

macro_rules! op_commute {
    (impl $imp:ident<$rhs:ty> for $lhs:ty, $method:ident, $output:ty) => {
        impl<T, N> $imp<$rhs> for $lhs
        where
            N: ArrayLength<T>,
        {
            type Output = $output;

            #[inline]
            fn $method(self, other: $rhs) -> Self::Output {
                $imp::$method(other, self)
            }
        }
    };
}

// scalar_specialization!(Add f32);

