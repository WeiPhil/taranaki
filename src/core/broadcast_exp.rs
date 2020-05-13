// macro_rules! op_ref_explicit {

//     (impl $imp:ident<$($explicit:ty),+> ($method:ident)) => {
//         $(
//             impl<N> $imp<$explicit> for &Array<$explicit, N>
//             where
//                 N: ArrayLength<$explicit>,
//             {
//                 type Output = Array<$explicit, N>;

//                 #[inline]
//                 fn $method(self, other: $explicit) -> Self::Output {
//                     $imp::$method(self.clone(), other)
//                 }
//             }
//         )+;
//     };
// }

// macro_rules! op_commute_explicit {

//     (impl $imp:ident<$($explicit:ty),+> ($method:ident)) => {
//         $(
//             impl<N> Array<$explicit, N> for $imp<$explicit>
//             where
//                 N: ArrayLength<$explicit>,
//             {
//                 type Output = Array<$explicit, N>;

//                 #[inline]
//                 fn $method(self, other: $explicit) -> Self::Output {
//                     $imp::$method(other, self)
//                 }
//             }
//         )+;
//     };
// }

// macro_rules! op_commute_all_ref_variants_explicit {
//     (impl $imp:ident<$($explicit:ty),+> ($method:ident)) => {
//         op_ref_explicit!(=imp, $($explicit), $method);
//         op_commute_explicit!(=imp, $($explicit), $method);
//     };
// }

// macro_rules! implement_op_explicit {
//     (impl $imp:ident<$($explicit:ty),+> ($method:ident), $fun:ident) => {
//         impl<T, N> $imp<$rhs> for $lhs
//         where
//             T: $imp<Output = T> + Clone + Default,
//             N: ArrayLength<T>,
//         {
//             type Output = $lhs;

//             #[inline]
//             fn $method(self, other: $rhs) -> Self::Output {
//                 $fun(self, other, $imp::$method)
//             }
//         }
//     };
// }

// /// ## Implement an assign-operator's trait

// macro_rules! implement_opassign_explicit {
//     (impl $imp:ident<$rhs:ty> ($method:ident) for $lhs:ty, $fun:ident) => {
//         impl<T, N> $imp<$rhs> for $lhs
//         where
//             T: $imp + Clone,
//             N: ArrayLength<T>,
//         {
//             #[inline]
//             fn $method(&mut self, other: $rhs) {
//                 $fun(self, other, $imp::$method)
//             }
//         }
//     };
// }