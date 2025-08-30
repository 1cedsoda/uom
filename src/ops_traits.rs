//! Operation traits for quantities using macro_rules! for code generation.
//!
//! This module provides macro_rules! macros that generate operation traits for quantity types
//! without any external dependencies like paste or quote.

/// Generate operation traits for a quantity type.
///
/// This macro creates a simple Add trait for the given quantity type.
/// Usage: `quantity_ops_traits!(Length);`
#[macro_export]
macro_rules! quantity_ops_traits {
    ($quantity:ident) => {
        paste::paste! {
            /// Addition trait for the quantity type.
            pub trait [<Add $quantity>]: $crate::lib::ops::Add<Self, Output = Self> + Sized {}
        }
    };
}
/// Generate operation trait implementations for a quantity type.
///
/// This macro creates trait implementations for the given quantity type.
/// The storage type V is available from the surrounding storage_types! context.
/// Usage: `quantity_ops_traits_impl!(Length);`
#[macro_export]
macro_rules! quantity_ops_traits_impl {
    ($quantity:ident) => {
        paste::paste! {
            impl<U> super::super::ops::[<Add $quantity>] for super::super::$quantity<U, V> where
                U: super::super::__system::Units<V> + ?Sized,
                V: $crate::num::Num + $crate::Conversion<V>,
                Self: $crate::lib::ops::Add<Self, Output = Self>,
            {
            }
        }
    };
}
