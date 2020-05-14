// @TODO: macros must include documentation

macro_rules! implement_op {
    (commutative $imp:ident<$rhs:ty> ($method:ident) for $lhs:ty, $fun:ident) => {
        implement_op!($imp<$rhs> ($method) for $lhs, $fun);
        implement_op!(__impl commute $imp<$rhs> ($method) for $lhs);
        implement_op!(__impl lhs ref $imp<$lhs> ($method) for $rhs, $lhs);
        implement_op!(__impl rhs ref $imp<$lhs> ($method) for $rhs, $lhs);
        implement_op!(__impl lhs ref rhs ref $imp<$lhs> ($method) for $rhs, $lhs);
    };
    ($imp:ident<$rhs:ty> ($method:ident) for $lhs:ty, $fun:ident) => {
        implement_op!(__impl $imp<$rhs> ($method) for $lhs, $fun);
        implement_op!(__impl lhs ref $imp<$rhs> ($method) for $lhs, $lhs);
        implement_op!(__impl rhs ref $imp<$rhs> ($method) for $lhs, $lhs);
        implement_op!(__impl lhs ref rhs ref $imp<$rhs> ($method) for $lhs, $lhs);
    };
    (__impl $imp:ident<$rhs:ty> ($method:ident) for $lhs:ty, $fun:ident) => {
        impl<T, N> $imp<$rhs> for $lhs
        where
            T: $imp<Output = T> + Clone + Default,
            N: ArrayLength<T>,
        {
            type Output = $lhs;

            #[inline]
            fn $method(self, other: $rhs) -> Self::Output {
                $fun(self, other, $imp::$method)
            }
        }
    };
    (__impl commute $imp:ident<$rhs:ty> ($method:ident) for $lhs:ty) => {
        impl<T, N> $imp<$lhs> for $rhs
        where
            T: $imp<Output = T> + Clone + Default,
            N: ArrayLength<T>,
        {
            type Output = $lhs;

            #[inline]
            fn $method(self, other: $lhs) -> Self::Output {
                $imp::$method(other, self)
            }
        }
    };
    (__impl lhs ref $imp:ident<$rhs:ty> ($method:ident) for $lhs:ty, $output:ty) => {
        impl<T, N> $imp<$rhs> for &$lhs
        where
            T: $imp<Output = T> + Clone + Default,
            N: ArrayLength<T>,
        {
            type Output = $output;

            #[inline]
            fn $method(self, other: $rhs) -> Self::Output {
                $imp::$method(self.clone(), other)
            }
        }
    };
    (__impl rhs ref $imp:ident<$rhs:ty> ($method:ident) for $lhs:ty, $output:ty) => {
        impl<T, N> $imp<&$rhs> for $lhs
        where
            T: $imp<Output = T> + Clone + Default,
            N: ArrayLength<T>,
        {
            type Output = $output;

            #[inline]
            fn $method(self, other: &$rhs) -> Self::Output {
                $imp::$method(self, other.clone())
            }
        }
    };
    (__impl lhs ref rhs ref $imp:ident<$rhs:ty> ($method:ident) for $lhs:ty, $output:ty) => {
        impl<'a, 'b, T, N> $imp<&'b $rhs> for &'a $lhs
        where
            T: $imp<Output = T> + Clone + Default,
            N: ArrayLength<T>,
        {
            type Output = $output;

            #[inline]
            fn $method(self, other: &'b $rhs) -> Self::Output {
                $imp::$method(self.clone(), other.clone())
            }
        }
    };
}

macro_rules! implement_opassign {
    ($imp:ident<$rhs:ty> ($method:ident) for $lhs:ty, $fun:ident) => {
        impl<T, N> $imp<$rhs> for $lhs
        where
            T: $imp + Clone,
            N: ArrayLength<T>,
        {
            #[inline]
            fn $method(&mut self, other: $rhs) {
                $fun(self, other, $imp::$method)
            }
        }

        impl<T, N> $imp<&$rhs> for $lhs
        where
            T: $imp + Clone,
            N: ArrayLength<T>,
        {
            #[inline]
            fn $method(&mut self, other: &$rhs) {
                $imp::$method(self, other.clone())
            }
        }
    };
}
