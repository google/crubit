// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated Rust bindings for the following C++ target:
// //rs_bindings_from_cc/test/golden:uses_not_crubit_exposed_cc

#![rustfmt::skip]
#![feature(cfi_encoding, custom_inner_attributes, negative_impls)]
#![allow(stable_features)]
#![allow(improper_ctypes)]
#![allow(nonstandard_style)]
#![allow(unused)]
#![allow(deprecated)]
#![allow(unknown_lints, suspicious_runtime_symbol_definitions)]
#![deny(warnings)]
// error: function `UseNotCrubitExposed` could not be bound
//   Unsupported parameter type `NotCrubitExposed not_crubit_exposed`:
//     crubit.rs/errors/unknown_target: the type is defined in
//       rs_bindings_from_cc/test/golden/not_crubit_exposed.h
//     which is not a public header of any Crubit-enabled target that
//       //rs_bindings_from_cc/test/golden:uses_not_crubit_exposed_cc
//     depends on directly. Either enable Crubit on the library that provides the header,
//     add that library as a direct dependency (and `#include` the header directly),
//     or move the type to a public header.

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "20CannotUpcastInCrubit"]
#[repr(C, align(4))]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=CannotUpcastInCrubit")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct CannotUpcastInCrubit {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 4],
}
/// Cannot infer `Send` because:
/// * base class subobjects are not represented as Rust fields
impl !Send for CannotUpcastInCrubit {}
/// Cannot infer `Sync` because:
/// * base class subobjects are not represented as Rust fields
impl !Sync for CannotUpcastInCrubit {}
unsafe impl ::cxx::ExternType for CannotUpcastInCrubit {
    type Id = ::cxx::type_id!("CannotUpcastInCrubit");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("CannotUpcastInCrubit"),
    crate::CannotUpcastInCrubit
);

impl Default for CannotUpcastInCrubit {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN20CannotUpcastInCrubitC1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

// 'CannotUpcastInCrubit' cannot be upcasted to 'NotCrubitExposed' because the base type doesn't have Crubit bindings: crubit.rs/errors/unknown_target: the type is defined in
//   rs_bindings_from_cc/test/golden/not_crubit_exposed.h
// which is not a public header of any Crubit-enabled target that
//   //rs_bindings_from_cc/test/golden:uses_not_crubit_exposed_cc
// depends on directly. Either enable Crubit on the library that provides the header,
// add that library as a direct dependency (and `#include` the header directly),
// or move the type to a public header.

pub mod c9 { // error: class `c9::Co` could not be bound
             //   Class templates are not yet supported
}

// namespace c9

// error: function `ReturnsCo` could not be bound
//   Cannot use an error type `c9::Co<struct NotCrubitExposed>` by value:
//     `c9::Co<NotCrubitExposed>` is unsupported because `NotCrubitExposed` is unavailable:
//     crubit.rs/errors/unknown_target: the type is defined in
//         rs_bindings_from_cc/test/golden/not_crubit_exposed.h
//       which is not a public header of any Crubit-enabled target that
//         //rs_bindings_from_cc/test/golden:uses_not_crubit_exposed_cc
//       depends on directly. Either enable Crubit on the library that provides the header,
//       add that library as a direct dependency (and `#include` the header directly),
//       or move the type to a public header.

/// Class template instantiations that aren't named by a C++ type alias.
pub mod zz_template_instantiations {
    // error: class `c9::Co<struct NotCrubitExposed>` could not be bound
    //   `c9::Co<NotCrubitExposed>` is unsupported because `NotCrubitExposed` is unavailable:
    //   crubit.rs/errors/unknown_target: the type is defined in
    //       rs_bindings_from_cc/test/golden/not_crubit_exposed.h
    //     which is not a public header of any Crubit-enabled target that
    //       //rs_bindings_from_cc/test/golden:uses_not_crubit_exposed_cc
    //     depends on directly. Either enable Crubit on the library that provides the header,
    //     add that library as a direct dependency (and `#include` the header directly),
    //     or move the type to a public header.
}
mod detail {
    #[allow(unused_imports)]
    use super::*;
    unsafe extern "C" {
        pub(crate) unsafe fn __rust_thunk___ZN20CannotUpcastInCrubitC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
    }
}

const _: () = {
    assert!(::core::mem::size_of::<crate::CannotUpcastInCrubit>() == 4);
    assert!(::core::mem::align_of::<crate::CannotUpcastInCrubit>() == 4);
    static_assertions::assert_impl_all!(crate::CannotUpcastInCrubit: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::CannotUpcastInCrubit: Drop);
};
