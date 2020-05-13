/// ## Borrowed versions of operators

// @TODO: macros must include documentation

macro_rules! op_lhs_ref {
    (impl $imp:ident<$rhs:ty> ($method:ident) for $lhs:ty) => {
        op_lhs_ref!(impl $imp<$rhs> ($method) for $lhs, $lhs);
    };
    (impl $imp:ident<$rhs:ty> ($method:ident) for $lhs:ty, $output:ty) => {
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
}

macro_rules! op_rhs_ref {
    (impl $imp:ident<$rhs:ty> ($method:ident) for $lhs:ty) => {
        op_rhs_ref!(impl $imp<$rhs> ($method) for $lhs, $lhs);
    };
    (impl $imp:ident<$rhs:ty> ($method:ident) for $lhs:ty, $output:ty) => {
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
}

macro_rules! op_both_refs {
    (impl $imp:ident<$rhs:ty> ($method:ident) for $lhs:ty) => {
        op_both_refs!(impl $imp<$rhs> ($method) for $lhs, $lhs);
    };
    (impl $imp:ident<$rhs:ty> ($method:ident) for $lhs:ty, $output:ty) => {        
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

/// Generate 3 implementations
macro_rules! op_all_ref_variants {
    (impl $imp:ident<$rhs:ty> ($method:ident) for $lhs:ty) => {
        op_all_ref_variants!(impl $imp<$rhs> ($method) for $lhs, $lhs);
    };
    (impl $imp:ident<$rhs:ty> ($method:ident) for $lhs:ty, $output:ty) => {        
        op_lhs_ref!(impl $imp<$rhs> ($method) for $lhs, $output);
        op_rhs_ref!(impl $imp<$rhs> ($method) for $lhs, $output);
        op_both_refs!(impl $imp<$rhs> ($method) for $lhs, $output);
    };
}

/// ## Borrowed versions of assign-operators

macro_rules! opassign_rhs_ref {
    (impl $imp:ident<$rhs:ty> ($method:ident) for $lhs:ty) => {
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

/// ## Commutative versions of anti-symmetric commutative operators

macro_rules! op_commute {
    (impl $imp:ident<$rhs:ty> ($method:ident) for $lhs:ty) => {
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
}

/// Generate 7 implementations
macro_rules! op_commute_all_ref_variants {
    (impl $imp:ident<$rhs:ty> ($method:ident) for $lhs:ty) => {
        // Borrowed versions of operator
        op_all_ref_variants!(impl $imp<$rhs> ($method) for $lhs);
        // Borrowed versions of commutated operator
        op_commute!(impl $imp<$rhs> ($method) for $lhs);
        op_all_ref_variants!(impl $imp<$lhs> ($method) for $rhs, $lhs);
    };
}

/// ## Implement an operator's trait

macro_rules! implement_op {
    (impl $imp:ident<$rhs:ty> ($method:ident) for $lhs:ty, $fun:ident) => {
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
}

/// ## Implement an assign-operator's trait

macro_rules! implement_opassign {
    (impl $imp:ident<$rhs:ty> ($method:ident) for $lhs:ty, $fun:ident) => {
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
    };
}

