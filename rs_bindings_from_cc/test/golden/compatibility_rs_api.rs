// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated Rust bindings for the following C++ target:
// //rs_bindings_from_cc/test/golden:compatibility_cc

#![rustfmt::skip]
#![feature(cfi_encoding, custom_inner_attributes, negative_impls)]
#![allow(stable_features)]
#![allow(improper_ctypes)]
#![allow(nonstandard_style)]
#![allow(unused)]
#![allow(deprecated)]
#![allow(unknown_lints, suspicious_runtime_symbol_definitions)]
#![deny(warnings)]
/// This type renames the special member functions so that they can be
/// overridden in Rust instead -- this is proof that you can write bindings
/// that are forward-compatible, as described in
/// additional_rust_srcs_for_crubit_bindings_aspect_hint.bzl
///
/// Not Rust-movable: the copy constructor is user-provided; annotate the type with CRUBIT_UNSAFE_BITWISE_RELOCATABLE if a memcpy move is sound
#[::ctor::recursively_pinned]
#[cfi_encoding = "14CompatibleType"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=CompatibleType")]
pub struct CompatibleType {
    __non_field_data: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 1],
}
/// Cannot infer `Sync` because:
/// * the type isn't trivially copyable, so C++ data that isn't represented as a Rust field is stored in `Cell`s, in case it holds `mutable` state
impl !Sync for CompatibleType {}
unsafe impl ::cxx::ExternType for CompatibleType {
    type Id = ::cxx::type_id!("CompatibleType");
    type Kind = ::cxx::kind::Opaque;
}
forward_declare::unsafe_define!(forward_declare::symbol!("CompatibleType"), crate::CompatibleType);
impl CompatibleType {
    #[inline(always)]
    pub fn renamed_default_constructor(__this: *mut Self) {
        unsafe { self::compatible_type::renamed_default_constructor(__this) }
    }
    #[inline(always)]
    pub fn renamed_copy_constructor<'__param_0>(__this: *mut Self, __param_0: &'__param_0 Self) {
        unsafe { self::compatible_type::renamed_copy_constructor(__this, __param_0) }
    }
    #[inline(always)]
    pub fn renamed_constructor(__this: *mut Self, __param_0: ::ffi_11::c_int) {
        unsafe { self::compatible_type::renamed_constructor(__this, __param_0) }
    }
}

impl<'__param_0> ::ctor::Assign<&'__param_0 Self> for CompatibleType {
    #[inline(always)]
    fn assign<'__this>(self: ::core::pin::Pin<&'__this mut Self>, __param_0: &'__param_0 Self) {
        unsafe {
            crate::detail::__rust_thunk___ZN14CompatibleTypeaSERKS_(self, __param_0);
        }
    }
}

pub mod compatible_type {
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn renamed_default_constructor(__this: *mut crate::CompatibleType) {
        unsafe { crate::detail::__rust_thunk___ZN14CompatibleTypeC1Ev(__this) }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn renamed_copy_constructor<'__param_0>(
        __this: *mut crate::CompatibleType,
        __param_0: &'__param_0 crate::CompatibleType,
    ) {
        unsafe { crate::detail::__rust_thunk___ZN14CompatibleTypeC1ERKS_(__this, __param_0) }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn renamed_constructor(__this: *mut crate::CompatibleType, __param_0: ::ffi_11::c_int) {
        unsafe { crate::detail::__rust_thunk___ZN14CompatibleTypeC1Ei(__this, __param_0) }
    }
}

mod detail {
    #[allow(unused_imports)]
    use super::*;
    unsafe extern "C" {
        #[link_name = "_ZN14CompatibleTypeC1Ev"]
        pub(crate) unsafe fn __rust_thunk___ZN14CompatibleTypeC1Ev(
            __this: *mut crate::CompatibleType,
        );
        #[link_name = "_ZN14CompatibleTypeC1ERKS_"]
        pub(crate) unsafe fn __rust_thunk___ZN14CompatibleTypeC1ERKS_<'__param_0>(
            __this: *mut crate::CompatibleType,
            __param_0: &'__param_0 crate::CompatibleType,
        );
        #[link_name = "_ZN14CompatibleTypeaSERKS_"]
        pub(crate) unsafe fn __rust_thunk___ZN14CompatibleTypeaSERKS_<'__param_0, '__this>(
            __this: ::core::pin::Pin<&'__this mut crate::CompatibleType>,
            __param_0: &'__param_0 crate::CompatibleType,
        ) -> ::core::pin::Pin<&'__this mut crate::CompatibleType>;
        #[link_name = "_ZN14CompatibleTypeC1Ei"]
        pub(crate) unsafe fn __rust_thunk___ZN14CompatibleTypeC1Ei(
            __this: *mut crate::CompatibleType,
            __param_0: ::ffi_11::c_int,
        );
    }
}

const _: () = {
    assert!(::core::mem::size_of::<crate::CompatibleType>() == 1);
    assert!(::core::mem::align_of::<crate::CompatibleType>() == 1);
    static_assertions::assert_not_impl_any!(crate::CompatibleType: Copy,Drop);
};
