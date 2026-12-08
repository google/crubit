// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated Rust bindings for the following C++ target:
// //rs_bindings_from_cc/test/assume_lifetimes:simple_string_view

#![rustfmt::skip]
#![feature(cfi_encoding, custom_inner_attributes, negative_impls)]
#![allow(stable_features)]
#![allow(improper_ctypes)]
#![allow(nonstandard_style)]
#![allow(unused)]
#![allow(deprecated)]
#![allow(unknown_lints, suspicious_runtime_symbol_definitions)]
#![deny(warnings)]
#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "2SV"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=SV")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct SV<'a> {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 1],
    __marker_a: ::core::marker::PhantomData<fn(&'a ()) -> &'a ()>,
}
unsafe impl<'a> ::cxx::ExternType for SV<'a> {
    type Id = ::cxx::type_id!("SV");
    type Kind = ::cxx::kind::Trivial;
}
impl ::core::fmt::Display for SV<'_> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        let mut f = ::lossy_formatter::LossyFormatter::new(f);
        if unsafe {
            crate::detail::__crubit_fmt__2SV___2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3asimple_5fstring_5fview(self,&mut f)
        } {
            ::core::result::Result::Ok(())
        } else {
            ::core::result::Result::Err(::core::fmt::Error)
        }
    }
}
forward_declare::unsafe_define!(forward_declare::symbol!("SV"), crate::SV<'_>);

impl<'a> Default for SV<'a> {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN2SVC1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

/// TODO(zarko): We should mark 'unknowns (or equivalent) as unsafe.
#[inline(always)]
pub fn sv_ident<'s>(s: crate::SV<'s>) -> crate::SV<'s> {
    let mut s = ::core::mem::MaybeUninit::new(s);
    unsafe {
        let mut __crubit_return = ::core::mem::MaybeUninit::<crate::SV<'s>>::uninit();
        crate::detail::__rust_thunk___Z8sv_ident2SV(
            &raw mut __crubit_return as *mut ::core::ffi::c_void,
            s.as_mut_ptr(),
        );
        __crubit_return.assume_init()
    }
}

/// # Safety
///
/// The caller must ensure that the following unsafe arguments are not misused by the function:
/// * `s`: the C++ function does not say how long it keeps this value or what it may store into it (its lifetime is unknown), so it is bound as `'static`
///
/// The C++ function does not say what the return value borrows from (its lifetime is unknown), so it is bound as `'static`. The caller must ensure that the data it borrows outlives it.
#[inline(always)]
pub unsafe fn sv_ident_unknown(s: crate::SV<'static>) -> crate::SV<'static> {
    let mut s = ::core::mem::MaybeUninit::new(s);
    unsafe {
        let mut __crubit_return = ::core::mem::MaybeUninit::<crate::SV<'static>>::uninit();
        crate::detail::__rust_thunk___Z16sv_ident_unknown2SV(
            &raw mut __crubit_return as *mut ::core::ffi::c_void,
            s.as_mut_ptr(),
        );
        __crubit_return.assume_init()
    }
}

/// # Safety
///
/// The caller must ensure that the following unsafe arguments are not misused by the function:
/// * `s`: the C++ function does not say how long it keeps this value or what it may store into it (its lifetime is unknown), so it is bound as `'static`
#[inline(always)]
pub unsafe fn sv_ident_unknown_elided(s: crate::SV<'static>) -> crate::SV<'static> {
    let mut s = ::core::mem::MaybeUninit::new(s);
    unsafe {
        let mut __crubit_return = ::core::mem::MaybeUninit::<crate::SV<'static>>::uninit();
        crate::detail::__rust_thunk___Z23sv_ident_unknown_elided2SV(
            &raw mut __crubit_return as *mut ::core::ffi::c_void,
            s.as_mut_ptr(),
        );
        __crubit_return.assume_init()
    }
}

#[inline(always)]
pub fn sv_make_raw<'lt>() -> crate::SV<'lt> {
    unsafe {
        let mut __crubit_return = ::core::mem::MaybeUninit::<crate::SV<'lt>>::uninit();
        crate::detail::__rust_thunk___Z11sv_make_rawv(
            &raw mut __crubit_return as *mut ::core::ffi::c_void,
        );
        __crubit_return.assume_init()
    }
}

pub type SVA<'__alias0> = crate::SV<'__alias0>;

#[inline(always)]
pub fn sva_lb<'__rv>(s: crate::SVA<'__rv>) -> crate::SVA<'__rv> {
    let mut s = ::core::mem::MaybeUninit::new(s);
    unsafe {
        let mut __crubit_return = ::core::mem::MaybeUninit::<crate::SVA<'__rv>>::uninit();
        crate::detail::__rust_thunk___Z6sva_lb2SV(
            &raw mut __crubit_return as *mut ::core::ffi::c_void,
            s.as_mut_ptr(),
        );
        __crubit_return.assume_init()
    }
}

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "6SVPair"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=SVPair")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct SVPair<'a, 'b> {
    pub count: ::ffi_11::c_int,
    __marker_a: ::core::marker::PhantomData<fn(&'a ()) -> &'a ()>,
    __marker_b: ::core::marker::PhantomData<fn(&'b ()) -> &'b ()>,
}
unsafe impl<'a, 'b> ::cxx::ExternType for SVPair<'a, 'b> {
    type Id = ::cxx::type_id!("SVPair");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("SVPair"), crate::SVPair<'_, '_>);

impl<'a, 'b> Default for SVPair<'a, 'b> {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN6SVPairC1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

mod detail {
    #[allow(unused_imports)]
    use super::*;
    unsafe extern "C" {
        pub(crate) unsafe fn __rust_thunk___ZN2SVC1Ev(__this: *mut ::core::ffi::c_void);
        pub(crate) unsafe fn __crubit_fmt__2SV___2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3asimple_5fstring_5fview(
            value: &crate::SV,
            formatter: &mut ::lossy_formatter::LossyFormatter,
        ) -> bool;
        pub(crate) unsafe fn __rust_thunk___Z8sv_ident2SV<'s>(
            __return: *mut ::core::ffi::c_void,
            s: *mut crate::SV<'s>,
        );
        pub(crate) unsafe fn __rust_thunk___Z16sv_ident_unknown2SV(
            __return: *mut ::core::ffi::c_void,
            s: *mut crate::SV<'static>,
        );
        pub(crate) unsafe fn __rust_thunk___Z23sv_ident_unknown_elided2SV(
            __return: *mut ::core::ffi::c_void,
            s: *mut crate::SV<'static>,
        );
        pub(crate) unsafe fn __rust_thunk___Z11sv_make_rawv<'lt>(
            __return: *mut ::core::ffi::c_void,
        );
        pub(crate) unsafe fn __rust_thunk___Z6sva_lb2SV<'__rv>(
            __return: *mut ::core::ffi::c_void,
            s: *mut crate::SVA<'__rv>,
        );
        pub(crate) unsafe fn __rust_thunk___ZN6SVPairC1Ev(__this: *mut ::core::ffi::c_void);
    }
}

const _: () = {
    assert!(::core::mem::size_of::<crate::SV>() == 1);
    assert!(::core::mem::align_of::<crate::SV>() == 1);
    static_assertions::assert_impl_all!(crate::SV<'static>: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::SV<'static>: Drop);

    assert!(::core::mem::size_of::<crate::SVPair>() == 4);
    assert!(::core::mem::align_of::<crate::SVPair>() == 4);
    static_assertions::assert_impl_all!(crate::SVPair<'static,'static>: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::SVPair<'static,'static>: Drop);
    assert!(::core::mem::offset_of!(crate::SVPair, count) == 0);
};
