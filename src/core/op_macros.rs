macro_rules! op_with_lhs_ref {
    (impl $imp:ident<$rhs:ty> ($method:ident) for $lhs:ty) => {
        impl<T, N> $imp<$rhs> for &$lhs
        where
            T: $imp<Output = T> + Default + Clone,
            N: ArrayLength<T>,
        {
            type Output = $lhs;

            #[inline]
            fn $method(self, other: $rhs) -> Self::Output {
                $imp::$method(self.clone(), other)
            }
        }
    };
}

macro_rules! op_with_rhs_ref {
    (impl $imp:ident<$rhs:ty> ($method:ident) for $lhs:ty) => {
        impl<T, N> $imp<&$rhs> for $lhs
        where
            T: $imp<Output = T> + Default + Clone,
            N: ArrayLength<T>,
        {
            type Output = $lhs;

            #[inline]
            fn $method(self, other: &$rhs) -> Self::Output {
                $imp::$method(self, other.clone())
            }
        }
    };
}

macro_rules! op_with_both_refs {
    (impl $imp:ident<$rhs:ty> ($method:ident) for $lhs:ty) => {
        impl<'a, 'b, T, N> $imp<&'b $rhs> for &'a $lhs
        where
            T: $imp<Output = T> + Default + Clone,
            N: ArrayLength<T>,
        {
            type Output = $lhs;

            #[inline]
            fn $method(self, other: &'b $rhs) -> Self::Output {
                $imp::$method(self.clone(), other.clone())
            }
        }
    };
}

macro_rules! op_all_ref_variants {
    (impl $imp:ident<$rhs:ty> ($method:ident) for $lhs:ty) => {
        op_with_lhs_ref!(impl $imp<$rhs> ($method) for $lhs);
        op_with_rhs_ref!(impl $imp<$rhs> ($method) for $lhs);
        op_with_both_refs!(impl $imp<$rhs> ($method) for $lhs);
    };
}