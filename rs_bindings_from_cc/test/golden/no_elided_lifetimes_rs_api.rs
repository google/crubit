// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated Rust bindings for the following C++ target:
// //rs_bindings_from_cc/test/golden:no_elided_lifetimes_cc

#![rustfmt::skip]
#![feature(cfi_encoding, custom_inner_attributes, impl_trait_in_assoc_type, negative_impls)]
#![allow(stable_features)]
#![allow(improper_ctypes)]
#![allow(nonstandard_style)]
#![allow(unused)]
#![allow(deprecated)]
#![allow(unknown_lints, suspicious_runtime_symbol_definitions)]
#![deny(warnings)]
#[inline(always)]
pub fn free_function<'p1>(p1: &'p1 mut ::ffi_11::c_int) -> ::cref::CMut<'p1, ::ffi_11::c_int> {
    unsafe { crate::detail::__rust_thunk___Z13free_functionRi(p1) }
}

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "1S"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=S")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct S {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 1],
}
unsafe impl ::cxx::ExternType for S {
    type Id = ::cxx::type_id!("S");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("S"), crate::S);
impl S {
    #[inline(always)]
    pub fn const_method<'__this, 'p1, 'p2>(
        &'__this self,
        p1: &'p1 mut ::ffi_11::c_int,
        p2: &'p2 mut ::ffi_11::c_int,
    ) -> ::cref::CMut<'__this, ::ffi_11::c_int> {
        unsafe { self::s::const_method(self, p1, p2) }
    }
    #[inline(always)]
    pub fn method<'__this, 'p1, 'p2>(
        &'__this mut self,
        p1: &'p1 mut ::ffi_11::c_int,
        p2: &'p2 mut ::ffi_11::c_int,
    ) -> ::cref::CMut<'__this, ::ffi_11::c_int> {
        unsafe { self::s::method(self, p1, p2) }
    }
}

impl Default for S {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN1SC1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

pub mod s {
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn const_method<'__this, 'p1, 'p2>(
        __this: &'__this crate::S,
        p1: &'p1 mut ::ffi_11::c_int,
        p2: &'p2 mut ::ffi_11::c_int,
    ) -> ::cref::CMut<'__this, ::ffi_11::c_int> {
        unsafe { crate::detail::__rust_thunk___ZNK1S12const_methodERiS0_(__this, p1, p2) }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn method<'__this, 'p1, 'p2>(
        __this: &'__this mut crate::S,
        p1: &'p1 mut ::ffi_11::c_int,
        p2: &'p2 mut ::ffi_11::c_int,
    ) -> ::cref::CMut<'__this, ::ffi_11::c_int> {
        unsafe { crate::detail::__rust_thunk___ZN1S6methodERiS0_(__this, p1, p2) }
    }
}

/// Not Rust-movable: destructor is user-provided; annotate the type with CRUBIT_UNSAFE_BITWISE_RELOCATABLE if a memcpy move is sound
#[::ctor::recursively_pinned(PinnedDrop)]
#[cfi_encoding = "44TriviallyCopyableButNontriviallyDestructible"]
#[repr(C)]
#[cfg_attr(
    not(doc),
    doc = "CRUBIT_ANNOTATE: cpp_type=TriviallyCopyableButNontriviallyDestructible"
)]
pub struct TriviallyCopyableButNontriviallyDestructible {
    __non_field_data: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 1],
}
/// Cannot infer `Sync` because:
/// * the type isn't trivially copyable, so C++ data that isn't represented as a Rust field is stored in `Cell`s, in case it holds `mutable` state
impl !Sync for TriviallyCopyableButNontriviallyDestructible {}
unsafe impl ::cxx::ExternType for TriviallyCopyableButNontriviallyDestructible {
    type Id = ::cxx::type_id!("TriviallyCopyableButNontriviallyDestructible");
    type Kind = ::cxx::kind::Opaque;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("TriviallyCopyableButNontriviallyDestructible"),
    crate::TriviallyCopyableButNontriviallyDestructible
);

impl<'__param_0> ::ctor::Assign<&'__param_0 Self> for TriviallyCopyableButNontriviallyDestructible {
    #[inline(always)]
    fn assign<'__this>(self: ::core::pin::Pin<&'__this mut Self>, __param_0: &'__param_0 Self) {
        unsafe {
            crate::detail::__rust_thunk___ZN44TriviallyCopyableButNontriviallyDestructibleaSERKS_(
                self, __param_0,
            );
        }
    }
}

impl<'__param_0> ::ctor::CtorNew<&'__param_0 Self>
    for TriviallyCopyableButNontriviallyDestructible
{
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: &'__param_0 Self) -> Self::CtorType {
        unsafe {
            ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                let mut __param_0 = args;
                crate::detail::__rust_thunk___ZN44TriviallyCopyableButNontriviallyDestructibleC1ERKS_(__crubit_dest as*mut::core::ffi::c_void,__param_0);
            })
        }
    }
}
impl<'__param_0> ::ctor::CtorNew<(&'__param_0 Self,)>
    for TriviallyCopyableButNontriviallyDestructible
{
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: (&'__param_0 Self,)) -> Self::CtorType {
        let (arg,) = args;
        <Self as ::ctor::CtorNew<&'__param_0 Self>>::ctor_new(arg)
    }
}

impl ::ctor::PinnedDrop for TriviallyCopyableButNontriviallyDestructible {
    #[inline(always)]
    unsafe fn pinned_drop<'__this>(self: ::core::pin::Pin<&'__this mut Self>) {
        unsafe {
            crate::detail::__rust_thunk___ZN44TriviallyCopyableButNontriviallyDestructibleD1Ev(self)
        }
    }
}

/// # Safety
///
/// The caller must ensure that the following unsafe arguments are not misused by the function:
/// * `p`: raw pointer
#[inline(always)]
pub unsafe fn take_pointer(p: *mut ::ffi_11::c_int) {
    unsafe { crate::detail::__rust_thunk___Z12take_pointerPi(p) }
}

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "12WrappedValue"]
#[repr(C, align(4))]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=WrappedValue")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct WrappedValue {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
    /// Reason for representing this field as a blob of bytes:
    /// Types of non-public C++ fields can be elided away
    pub(crate) value_: [::core::mem::MaybeUninit<u8>; 4],
}
/// Cannot infer `Send` because:
/// * field `value_` is represented as opaque bytes
impl !Send for WrappedValue {}
/// Cannot infer `Sync` because:
/// * field `value_` is represented as opaque bytes
impl !Sync for WrappedValue {}
unsafe impl ::cxx::ExternType for WrappedValue {
    type Id = ::cxx::type_id!("WrappedValue");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("WrappedValue"), crate::WrappedValue);

impl From<::ffi_11::c_int> for WrappedValue {
    #[inline(always)]
    fn from(args: ::ffi_11::c_int) -> Self {
        let mut value = args;
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN12WrappedValueC1Ei(&raw mut tmp as *mut _, value);
            tmp.assume_init()
        }
    }
}
impl ::ctor::CtorNew<::ffi_11::c_int> for WrappedValue {
    type CtorType = Self;
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: ::ffi_11::c_int) -> Self::CtorType {
        <Self as From<::ffi_11::c_int>>::from(args)
    }
}

impl<'__this, 'rhs> ::core::ops::Add<&'rhs crate::WrappedValue> for &'__this crate::WrappedValue {
    type Output = crate::WrappedValue;
    #[inline(always)]
    fn add(self, rhs: &'rhs crate::WrappedValue) -> Self::Output {
        unsafe {
            let mut __crubit_return = ::core::mem::MaybeUninit::<crate::WrappedValue>::uninit();
            crate::detail::__rust_thunk___ZNK12WrappedValueplERKS_(
                &raw mut __crubit_return as *mut ::core::ffi::c_void,
                self,
                rhs,
            );
            __crubit_return.assume_init()
        }
    }
}

mod detail {
    #[allow(unused_imports)]
    use super::*;
    unsafe extern "C" {
        #[link_name = "_Z13free_functionRi"]
        pub(crate) unsafe fn __rust_thunk___Z13free_functionRi<'p1>(
            p1: &'p1 mut ::ffi_11::c_int,
        ) -> ::cref::CMut<'p1, ::ffi_11::c_int>;
        pub(crate) unsafe fn __rust_thunk___ZN1SC1Ev(__this: *mut ::core::ffi::c_void);
        #[link_name = "_ZNK1S12const_methodERiS0_"]
        pub(crate) unsafe fn __rust_thunk___ZNK1S12const_methodERiS0_<'__this, 'p1, 'p2>(
            __this: &'__this crate::S,
            p1: &'p1 mut ::ffi_11::c_int,
            p2: &'p2 mut ::ffi_11::c_int,
        ) -> ::cref::CMut<'__this, ::ffi_11::c_int>;
        #[link_name = "_ZN1S6methodERiS0_"]
        pub(crate) unsafe fn __rust_thunk___ZN1S6methodERiS0_<'__this, 'p1, 'p2>(
            __this: &'__this mut crate::S,
            p1: &'p1 mut ::ffi_11::c_int,
            p2: &'p2 mut ::ffi_11::c_int,
        ) -> ::cref::CMut<'__this, ::ffi_11::c_int>;
        pub(crate) unsafe fn __rust_thunk___ZN44TriviallyCopyableButNontriviallyDestructibleaSERKS_<
            '__param_0,
            '__this,
        >(
            __this: ::core::pin::Pin<
                &'__this mut crate::TriviallyCopyableButNontriviallyDestructible,
            >,
            __param_0: &'__param_0 crate::TriviallyCopyableButNontriviallyDestructible,
        ) -> ::core::pin::Pin<&'__this mut crate::TriviallyCopyableButNontriviallyDestructible>;
        pub(crate) unsafe fn __rust_thunk___ZN44TriviallyCopyableButNontriviallyDestructibleC1ERKS_<
            '__param_0,
        >(
            __this: *mut ::core::ffi::c_void,
            __param_0: &'__param_0 crate::TriviallyCopyableButNontriviallyDestructible,
        );
        #[link_name = "_ZN44TriviallyCopyableButNontriviallyDestructibleD1Ev"]
        pub(crate) unsafe fn __rust_thunk___ZN44TriviallyCopyableButNontriviallyDestructibleD1Ev<
            '__this,
        >(
            __this: ::core::pin::Pin<
                &'__this mut crate::TriviallyCopyableButNontriviallyDestructible,
            >,
        );
        #[link_name = "_Z12take_pointerPi"]
        pub(crate) unsafe fn __rust_thunk___Z12take_pointerPi(p: *mut ::ffi_11::c_int);
        pub(crate) unsafe fn __rust_thunk___ZN12WrappedValueC1Ei(
            __this: *mut ::core::ffi::c_void,
            value: ::ffi_11::c_int,
        );
        pub(crate) unsafe fn __rust_thunk___ZNK12WrappedValueplERKS_<'__this, 'rhs>(
            __return: *mut ::core::ffi::c_void,
            __this: &'__this crate::WrappedValue,
            rhs: &'rhs crate::WrappedValue,
        );
    }
}

const _: () = {
    assert!(::core::mem::size_of::<crate::S>() == 1);
    assert!(::core::mem::align_of::<crate::S>() == 1);
    static_assertions::assert_impl_all!(crate::S: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::S: Drop);

    assert!(::core::mem::size_of::<crate::TriviallyCopyableButNontriviallyDestructible>() == 1);
    assert!(::core::mem::align_of::<crate::TriviallyCopyableButNontriviallyDestructible>() == 1);
    static_assertions::assert_impl_all!(crate::TriviallyCopyableButNontriviallyDestructible: Drop);
    static_assertions::assert_not_impl_any!(crate::TriviallyCopyableButNontriviallyDestructible: Copy);

    assert!(::core::mem::size_of::<crate::WrappedValue>() == 4);
    assert!(::core::mem::align_of::<crate::WrappedValue>() == 4);
    static_assertions::assert_impl_all!(crate::WrappedValue: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::WrappedValue: Drop);
    assert!(::core::mem::offset_of!(crate::WrappedValue, value_) == 0);
};
