// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated Rust bindings for the following C++ target:
// //rs_bindings_from_cc/test/assume_lifetimes:thread_safe

#![rustfmt::skip]
#![feature(cfi_encoding, custom_inner_attributes, impl_trait_in_assoc_type, negative_impls)]
#![allow(stable_features)]
#![allow(improper_ctypes)]
#![allow(nonstandard_style)]
#![allow(unused)]
#![allow(deprecated)]
#![allow(unknown_lints, suspicious_runtime_symbol_definitions)]
#![deny(warnings)]
/// Not Rust-movable: type is neither copyable nor movable
#[::ctor::recursively_pinned]
#[cfi_encoding = "10ThreadSafe"]
#[repr(C, align(4))]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=ThreadSafe")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_thread_safe=")]
pub struct ThreadSafe {
    __opaque: ::core::cell::UnsafeCell<[::core::mem::MaybeUninit<u8>; 4]>,
}
unsafe impl Send for ThreadSafe {}
unsafe impl Sync for ThreadSafe {}
unsafe impl ::cxx::ExternType for ThreadSafe {
    type Id = ::cxx::type_id!("ThreadSafe");
    type Kind = ::cxx::kind::Opaque;
}
forward_declare::unsafe_define!(forward_declare::symbol!("ThreadSafe"), crate::ThreadSafe);
impl ThreadSafe {
    #[inline(always)]
    pub fn get<'__this>(&'__this self) -> ::ffi_11::c_int {
        unsafe { self::thread_safe::get(self) }
    }
    #[inline(always)]
    pub fn non_const_get<'__this>(&'__this self) -> ::ffi_11::c_int {
        unsafe { self::thread_safe::non_const_get(self) }
    }
    #[inline(always)]
    pub fn self_ref<'__this>(&'__this self) -> &'__this crate::ThreadSafe {
        unsafe { self::thread_safe::self_ref(self) }
    }
    #[inline(always)]
    pub fn const_self_ref<'__this>(&'__this self) -> &'__this crate::ThreadSafe {
        unsafe { self::thread_safe::const_self_ref(self) }
    }
}

impl ::ctor::CtorNew<::ffi_11::c_int> for ThreadSafe {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: ::ffi_11::c_int) -> Self::CtorType {
        unsafe {
            ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                let mut value = args;
                crate::detail::__rust_thunk___ZN10ThreadSafeC1Ei(
                    __crubit_dest as *mut ::core::ffi::c_void,
                    value,
                );
            })
        }
    }
}
impl ::ctor::CtorNew<(::ffi_11::c_int,)> for ThreadSafe {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: (::ffi_11::c_int,)) -> Self::CtorType {
        let (arg,) = args;
        <Self as ::ctor::CtorNew<::ffi_11::c_int>>::ctor_new(arg)
    }
}

pub mod thread_safe {
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn get<'__this>(__this: &'__this crate::ThreadSafe) -> ::ffi_11::c_int {
        unsafe { crate::detail::__rust_thunk___ZNK10ThreadSafe3getEv(__this) }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn non_const_get<'__this>(__this: &'__this crate::ThreadSafe) -> ::ffi_11::c_int {
        unsafe { crate::detail::__rust_thunk___ZN10ThreadSafe13non_const_getEv(__this) }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn self_ref<'__this>(__this: &'__this crate::ThreadSafe) -> &'__this crate::ThreadSafe {
        unsafe { crate::detail::__rust_thunk___ZN10ThreadSafe8self_refEv(__this) }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn const_self_ref<'__this>(
        __this: &'__this crate::ThreadSafe,
    ) -> &'__this crate::ThreadSafe {
        unsafe { crate::detail::__rust_thunk___ZNK10ThreadSafe14const_self_refEv(__this) }
    }
}

/// Not Rust-movable: member `ts_` is not bitwise-relocatable: type is neither copyable nor movable
#[::ctor::recursively_pinned]
#[cfi_encoding = "6Holder"]
#[repr(C, align(4))]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=Holder")]
pub struct Holder {
    __non_field_data: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 0],
    /// Reason for representing this field as a blob of bytes:
    /// Types of non-public C++ fields can be elided away
    pub(crate) ts_: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 4],
}
/// Cannot infer `Send` because:
/// * field `ts_` is represented as opaque bytes
impl !Send for Holder {}
/// Cannot infer `Sync` because:
/// * field `ts_` is represented as opaque bytes
impl !Sync for Holder {}
unsafe impl ::cxx::ExternType for Holder {
    type Id = ::cxx::type_id!("Holder");
    type Kind = ::cxx::kind::Opaque;
}
forward_declare::unsafe_define!(forward_declare::symbol!("Holder"), crate::Holder);
impl Holder {
    #[inline(always)]
    pub fn thread_safe<'__this>(
        self: ::core::pin::Pin<&'__this mut Self>,
    ) -> &'__this crate::ThreadSafe {
        unsafe { self::holder::thread_safe(self) }
    }
    #[inline(always)]
    pub fn const_thread_safe<'__this>(&'__this self) -> &'__this crate::ThreadSafe {
        unsafe { self::holder::const_thread_safe(self) }
    }
}

impl ::ctor::CtorNew<::ffi_11::c_int> for Holder {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: ::ffi_11::c_int) -> Self::CtorType {
        unsafe {
            ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                let mut value = args;
                crate::detail::__rust_thunk___ZN6HolderC1Ei(
                    __crubit_dest as *mut ::core::ffi::c_void,
                    value,
                );
            })
        }
    }
}
impl ::ctor::CtorNew<(::ffi_11::c_int,)> for Holder {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: (::ffi_11::c_int,)) -> Self::CtorType {
        let (arg,) = args;
        <Self as ::ctor::CtorNew<::ffi_11::c_int>>::ctor_new(arg)
    }
}

pub mod holder {
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn thread_safe<'__this>(
        __this: ::core::pin::Pin<&'__this mut crate::Holder>,
    ) -> &'__this crate::ThreadSafe {
        unsafe { crate::detail::__rust_thunk___ZN6Holder11thread_safeEv(__this) }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn const_thread_safe<'__this>(
        __this: &'__this crate::Holder,
    ) -> &'__this crate::ThreadSafe {
        unsafe { crate::detail::__rust_thunk___ZNK6Holder17const_thread_safeEv(__this) }
    }
}

#[inline(always)]
pub fn identity<'s>(s: &'s crate::ThreadSafe) -> &'s crate::ThreadSafe {
    unsafe { crate::detail::__rust_thunk___Z8identityR10ThreadSafe(s) }
}

#[inline(always)]
pub fn const_identity<'s>(s: &'s crate::ThreadSafe) -> &'s crate::ThreadSafe {
    unsafe { crate::detail::__rust_thunk___Z14const_identityRK10ThreadSafe(s) }
}

#[inline(always)]
pub fn get_singleton() -> &'static crate::ThreadSafe {
    unsafe { crate::detail::__rust_thunk___Z13get_singletonv() }
}

#[inline(always)]
pub fn get_const_singleton() -> &'static crate::ThreadSafe {
    unsafe { crate::detail::__rust_thunk___Z19get_const_singletonv() }
}

mod detail {
    #[allow(unused_imports)]
    use super::*;
    unsafe extern "C" {
        pub(crate) unsafe fn __rust_thunk___ZN10ThreadSafeC1Ei(
            __this: *mut ::core::ffi::c_void,
            value: ::ffi_11::c_int,
        );
        pub(crate) unsafe fn __rust_thunk___ZNK10ThreadSafe3getEv<'__this>(
            __this: &'__this crate::ThreadSafe,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___ZN10ThreadSafe13non_const_getEv<'__this>(
            __this: &'__this crate::ThreadSafe,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___ZN10ThreadSafe8self_refEv<'__this>(
            __this: &'__this crate::ThreadSafe,
        ) -> &'__this crate::ThreadSafe;
        pub(crate) unsafe fn __rust_thunk___ZNK10ThreadSafe14const_self_refEv<'__this>(
            __this: &'__this crate::ThreadSafe,
        ) -> &'__this crate::ThreadSafe;
        pub(crate) unsafe fn __rust_thunk___ZN6HolderC1Ei(
            __this: *mut ::core::ffi::c_void,
            value: ::ffi_11::c_int,
        );
        pub(crate) unsafe fn __rust_thunk___ZN6Holder11thread_safeEv<'__this>(
            __this: ::core::pin::Pin<&'__this mut crate::Holder>,
        ) -> &'__this crate::ThreadSafe;
        pub(crate) unsafe fn __rust_thunk___ZNK6Holder17const_thread_safeEv<'__this>(
            __this: &'__this crate::Holder,
        ) -> &'__this crate::ThreadSafe;
        #[link_name = "_Z8identityR10ThreadSafe"]
        pub(crate) unsafe fn __rust_thunk___Z8identityR10ThreadSafe<'s>(
            s: &'s crate::ThreadSafe,
        ) -> &'s crate::ThreadSafe;
        #[link_name = "_Z14const_identityRK10ThreadSafe"]
        pub(crate) unsafe fn __rust_thunk___Z14const_identityRK10ThreadSafe<'s>(
            s: &'s crate::ThreadSafe,
        ) -> &'s crate::ThreadSafe;
        #[link_name = "_Z13get_singletonv"]
        pub(crate) unsafe fn __rust_thunk___Z13get_singletonv() -> &'static crate::ThreadSafe;
        #[link_name = "_Z19get_const_singletonv"]
        pub(crate) unsafe fn __rust_thunk___Z19get_const_singletonv() -> &'static crate::ThreadSafe;
    }
}

const _: () = {
    assert!(::core::mem::size_of::<crate::ThreadSafe>() == 4);
    assert!(::core::mem::align_of::<crate::ThreadSafe>() == 4);
    static_assertions::assert_impl_all!(crate::ThreadSafe: Send,Sync);
    static_assertions::assert_not_impl_any!(crate::ThreadSafe: Copy,Drop);
    assert!(::core::mem::size_of::<crate::Holder>() == 4);
    assert!(::core::mem::align_of::<crate::Holder>() == 4);
    static_assertions::assert_not_impl_any!(crate::Holder: Copy,Drop);
    assert!(::core::mem::offset_of!(crate::Holder, ts_) == 0);
};
