// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated Rust bindings for the following C++ target:
// //rs_bindings_from_cc/test/assume_lifetimes:crefs

#![rustfmt::skip]
#![feature(cfi_encoding, custom_inner_attributes, negative_impls)]
#![allow(stable_features)]
#![allow(improper_ctypes)]
#![allow(nonstandard_style)]
#![allow(unused)]
#![allow(deprecated)]
#![allow(unknown_lints, suspicious_runtime_symbol_definitions)]
#![deny(warnings)]
#[inline(always)]
pub fn id_cmut<'x>(x: &'x mut ::ffi_11::c_int) -> ::cref::CMut<'x, ::ffi_11::c_int> {
    unsafe { crate::detail::__rust_thunk___Z7id_cmutRi(x) }
}

#[inline(always)]
pub fn id_cref<'x>(x: &'x ::ffi_11::c_int) -> ::cref::CRef<'x, ::ffi_11::c_int> {
    unsafe { crate::detail::__rust_thunk___Z7id_crefRKi(x) }
}

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "11RefOperator"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=RefOperator")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct RefOperator {
    pub value: ::ffi_11::c_int,
}
unsafe impl ::cxx::ExternType for RefOperator {
    type Id = ::cxx::type_id!("RefOperator");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("RefOperator"), crate::RefOperator);

impl Default for RefOperator {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN11RefOperatorC1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

impl<'__this> ::core::ops::Add<::ffi_11::c_int> for &'__this crate::RefOperator {
    type Output = ::cref::CMut<'__this, crate::RefOperator>;
    #[inline(always)]
    fn add(self, __param_0: ::ffi_11::c_int) -> Self::Output {
        unsafe { crate::detail::__rust_thunk___ZNK11RefOperatorplEi(self, __param_0) }
    }
}

impl<'__this> ::core::ops::Sub<::ffi_11::c_int> for &'__this crate::RefOperator {
    type Output = ::cref::CRef<'__this, ::ffi_11::c_int>;
    #[inline(always)]
    fn sub(self, __param_0: ::ffi_11::c_int) -> Self::Output {
        unsafe { crate::detail::__rust_thunk___ZNK11RefOperatormiEi(self, __param_0) }
    }
}

mod detail {
    #[allow(unused_imports)]
    use super::*;
    unsafe extern "C" {
        #[link_name = "_Z7id_cmutRi"]
        pub(crate) unsafe fn __rust_thunk___Z7id_cmutRi<'x>(
            x: &'x mut ::ffi_11::c_int,
        ) -> ::cref::CMut<'x, ::ffi_11::c_int>;
        #[link_name = "_Z7id_crefRKi"]
        pub(crate) unsafe fn __rust_thunk___Z7id_crefRKi<'x>(
            x: &'x ::ffi_11::c_int,
        ) -> ::cref::CRef<'x, ::ffi_11::c_int>;
        pub(crate) unsafe fn __rust_thunk___ZN11RefOperatorC1Ev(__this: *mut ::core::ffi::c_void);
        #[link_name = "_ZNK11RefOperatorplEi"]
        pub(crate) unsafe fn __rust_thunk___ZNK11RefOperatorplEi<'__this>(
            __this: &'__this crate::RefOperator,
            __param_0: ::ffi_11::c_int,
        ) -> ::cref::CMut<'__this, crate::RefOperator>;
        #[link_name = "_ZNK11RefOperatormiEi"]
        pub(crate) unsafe fn __rust_thunk___ZNK11RefOperatormiEi<'__this>(
            __this: &'__this crate::RefOperator,
            __param_0: ::ffi_11::c_int,
        ) -> ::cref::CRef<'__this, ::ffi_11::c_int>;
    }
}

const _: () = {
    assert!(::core::mem::size_of::<crate::RefOperator>() == 4);
    assert!(::core::mem::align_of::<crate::RefOperator>() == 4);
    static_assertions::assert_impl_all!(crate::RefOperator: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::RefOperator: Drop);
    assert!(::core::mem::offset_of!(crate::RefOperator, value) == 0);
};
