// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated Rust bindings for the following C++ target:
// //rs_bindings_from_cc/test/golden:conversion_operators_cc

#![rustfmt::skip]
#![feature(cfi_encoding, custom_inner_attributes, impl_trait_in_assoc_type, negative_impls)]
#![allow(stable_features)]
#![allow(improper_ctypes)]
#![allow(nonstandard_style)]
#![allow(unused)]
#![allow(deprecated)]
#![allow(unknown_lints, suspicious_runtime_symbol_definitions)]
#![deny(warnings)]
#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "15DstLocalMovable"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=DstLocalMovable")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct DstLocalMovable {
    pub val: ::ffi_11::c_int,
}
unsafe impl ::cxx::ExternType for DstLocalMovable {
    type Id = ::cxx::type_id!("DstLocalMovable");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("DstLocalMovable"),
    crate::DstLocalMovable
);

impl Default for DstLocalMovable {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN15DstLocalMovableC1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

/// Not Rust-movable: type is neither copyable nor movable
#[::ctor::recursively_pinned]
#[cfi_encoding = "18DstLocalNonMovable"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=DstLocalNonMovable")]
pub struct DstLocalNonMovable {
    __non_field_data: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 0],
    pub val: ::ffi_11::c_int,
}
/// Cannot infer `Sync` because:
/// * the type isn't trivially copyable, so C++ data that isn't represented as a Rust field is stored in `Cell`s, in case it holds `mutable` state
impl !Sync for DstLocalNonMovable {}
unsafe impl ::cxx::ExternType for DstLocalNonMovable {
    type Id = ::cxx::type_id!("DstLocalNonMovable");
    type Kind = ::cxx::kind::Opaque;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("DstLocalNonMovable"),
    crate::DstLocalNonMovable
);

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "3Src"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=Src")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct Src {
    pub value: ::ffi_11::c_int,
}
unsafe impl ::cxx::ExternType for Src {
    type Id = ::cxx::type_id!("Src");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("Src"), crate::Src);

impl Default for Src {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN3SrcC1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

impl<'__this> From<&'__this crate::Src> for ::cref::CRef<'__this, ::ffi_11::c_int> {
    #[inline(always)]
    fn from(args: &'__this crate::Src) -> Self {
        let mut __this = args;
        unsafe { crate::detail::__rust_thunk___ZNK3SrccvRKiEv(__this) }
    }
}

impl<'__this> From<&'__this mut crate::Src> for ::cref::CMut<'__this, ::ffi_11::c_int> {
    #[inline(always)]
    fn from(args: &'__this mut crate::Src) -> Self {
        let mut __this = args;
        unsafe { crate::detail::__rust_thunk___ZN3SrccvRiEv(__this) }
    }
}

impl<'__this> From<&'__this crate::Src> for crate::DstLocalMovable {
    #[inline(always)]
    fn from(args: &'__this crate::Src) -> Self {
        let mut __this = args;
        unsafe {
            let mut __crubit_return = ::core::mem::MaybeUninit::<crate::DstLocalMovable>::uninit();
            crate::detail::__rust_thunk___ZNK3Srccv15DstLocalMovableEv(
                &raw mut __crubit_return as *mut ::core::ffi::c_void,
                __this,
            );
            __crubit_return.assume_init()
        }
    }
}

impl<'__this> ::ctor::CtorNew<&'__this crate::Src> for crate::DstLocalNonMovable {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: &'__this crate::Src) -> Self::CtorType {
        unsafe {
            ::ctor::FnCtor::new(move |__crubit_dest: *mut crate::DstLocalNonMovable| {
                let mut __this = args;
                crate::detail::__rust_thunk___ZNK3Srccv18DstLocalNonMovableEv(
                    __crubit_dest as *mut ::core::ffi::c_void,
                    __this,
                );
            })
        }
    }
}

impl<'__this> From<&'__this crate::Src> for ::ffi_11::c_int {
    #[inline(always)]
    fn from(args: &'__this crate::Src) -> Self {
        let mut __this = args;
        unsafe { crate::detail::__rust_thunk___ZNK3SrccviEv(__this) }
    }
}

impl<'__this> From<&'__this mut crate::Src> for f64 {
    #[inline(always)]
    fn from(args: &'__this mut crate::Src) -> Self {
        let mut __this = args;
        unsafe { crate::detail::__rust_thunk___ZN3SrccvdEv(__this) }
    }
}

mod detail {
    #[allow(unused_imports)]
    use super::*;
    unsafe extern "C" {
        pub(crate) unsafe fn __rust_thunk___ZN15DstLocalMovableC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
        pub(crate) unsafe fn __rust_thunk___ZN3SrcC1Ev(__this: *mut ::core::ffi::c_void);
        #[link_name = "_ZNK3SrccvRKiEv"]
        pub(crate) unsafe fn __rust_thunk___ZNK3SrccvRKiEv<'__this>(
            __this: &'__this crate::Src,
        ) -> ::cref::CRef<'__this, ::ffi_11::c_int>;
        #[link_name = "_ZN3SrccvRiEv"]
        pub(crate) unsafe fn __rust_thunk___ZN3SrccvRiEv<'__this>(
            __this: &'__this mut crate::Src,
        ) -> ::cref::CMut<'__this, ::ffi_11::c_int>;
        pub(crate) unsafe fn __rust_thunk___ZNK3Srccv15DstLocalMovableEv<'__this>(
            __return: *mut ::core::ffi::c_void,
            __this: &'__this crate::Src,
        );
        pub(crate) unsafe fn __rust_thunk___ZNK3Srccv18DstLocalNonMovableEv<'__this>(
            __return: *mut ::core::ffi::c_void,
            __this: &'__this crate::Src,
        );
        #[link_name = "_ZNK3SrccviEv"]
        pub(crate) unsafe fn __rust_thunk___ZNK3SrccviEv<'__this>(
            __this: &'__this crate::Src,
        ) -> ::ffi_11::c_int;
        #[link_name = "_ZN3SrccvdEv"]
        pub(crate) unsafe fn __rust_thunk___ZN3SrccvdEv<'__this>(
            __this: &'__this mut crate::Src,
        ) -> f64;
    }
}

const _: () = {
    assert!(::core::mem::size_of::<crate::DstLocalMovable>() == 4);
    assert!(::core::mem::align_of::<crate::DstLocalMovable>() == 4);
    static_assertions::assert_impl_all!(crate::DstLocalMovable: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::DstLocalMovable: Drop);
    assert!(::core::mem::offset_of!(crate::DstLocalMovable, val) == 0);
    assert!(::core::mem::size_of::<crate::DstLocalNonMovable>() == 4);
    assert!(::core::mem::align_of::<crate::DstLocalNonMovable>() == 4);
    static_assertions::assert_not_impl_any!(crate::DstLocalNonMovable: Copy,Drop);
    assert!(::core::mem::offset_of!(crate::DstLocalNonMovable, val) == 0);
    assert!(::core::mem::size_of::<crate::Src>() == 4);
    assert!(::core::mem::align_of::<crate::Src>() == 4);
    static_assertions::assert_impl_all!(crate::Src: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::Src: Drop);
    assert!(::core::mem::offset_of!(crate::Src, value) == 0);
};
