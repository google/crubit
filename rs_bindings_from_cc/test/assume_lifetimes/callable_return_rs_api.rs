// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated Rust bindings for the following C++ target:
// //rs_bindings_from_cc/test/assume_lifetimes:callable_return

#![rustfmt::skip]
#![feature(cfi_encoding, custom_inner_attributes, negative_impls)]
#![allow(stable_features)]
#![allow(improper_ctypes)]
#![allow(nonstandard_style)]
#![allow(unused)]
#![allow(deprecated)]
#![allow(unknown_lints, suspicious_runtime_symbol_definitions)]
#![deny(warnings)]
extern crate alloc;

/// A view that borrows an `int`.
#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "7IntView"]
#[repr(C, align(8))]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=IntView")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct IntView<'a> {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
    /// Reason for representing this field as a blob of bytes:
    /// Types of non-public C++ fields can be elided away
    pub(crate) value_: [::core::mem::MaybeUninit<u8>; 8],
    __marker_a: ::core::marker::PhantomData<fn(&'a ()) -> &'a ()>,
}
/// Cannot infer `Send` because:
/// * field `value_` is represented as opaque bytes
impl<'a> !Send for IntView<'a> {}
/// Cannot infer `Sync` because:
/// * field `value_` is represented as opaque bytes
impl<'a> !Sync for IntView<'a> {}
unsafe impl<'a> ::cxx::ExternType for IntView<'a> {
    type Id = ::cxx::type_id!("IntView");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("IntView"), crate::IntView<'_>);
impl<'a> IntView<'a> {
    #[inline(always)]
    pub fn Get<'__this>(&'__this self) -> ::ffi_11::c_int {
        unsafe { self::int_view::Get(self) }
    }
}

impl<'a> From<&'a ::ffi_11::c_int> for IntView<'a> {
    #[inline(always)]
    fn from(args: &'a ::ffi_11::c_int) -> Self {
        let mut value = args;
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN7IntViewC1ERKi(&raw mut tmp as *mut _, value);
            tmp.assume_init()
        }
    }
}
impl<'a> ::ctor::CtorNew<&'a ::ffi_11::c_int> for IntView<'a> {
    type CtorType = Self;
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: &'a ::ffi_11::c_int) -> Self::CtorType {
        <Self as From<&'a ::ffi_11::c_int>>::from(args)
    }
}

pub mod int_view {
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn Get<'__this, 'a>(__this: &'__this crate::IntView<'a>) -> ::ffi_11::c_int {
        unsafe { crate::detail::__rust_thunk___ZNK7IntView3GetEv(__this) }
    }
}

/// Returns a callable whose results borrow from state owned by the callable.
///
/// Lifetimes cannot be written inside a callable signature, so the lifetime of
/// the `IntView` returned by the callable is unknown, and the function must be
/// `unsafe`.
///
/// # Safety
///
/// The returned callable's results have a lifetime that cannot be written in C++ (lifetimes cannot appear inside a callable signature), so they are bound as `'static`. They may borrow from the callable itself or from other data; the caller must ensure that each result does not outlive what it borrows from.
#[inline(always)]
pub unsafe fn MakeIntViewGetter() -> ::alloc::boxed::Box<
    dyn ::core::ops::Fn() -> crate::IntView<'static>
        + ::core::marker::Send
        + ::core::marker::Sync
        + 'static,
> {
    unsafe {
        ::crubit_support::bridge::unstable_return!(@::any_invocable::AnyInvocableAbi::<dyn::core::ops::Fn()->crate::IntView<'static>+::core::marker::Send+::core::marker::Sync+'static>::new(::alloc::boxed::Box::new(||->crate::IntView<'static>{ ::core::panic!("moved-from value") }),|raw_any_invocable: ::cc_std::std::unique_ptr<::any_invocable::RawAnyInvocable>|->::alloc::boxed::Box<dyn::core::ops::Fn()->crate::IntView<'static>+::core::marker::Send+::core::marker::Sync+'static>{ ::alloc::boxed::Box::new(move||->crate::IntView<'static>{ let mut out=::core::mem::MaybeUninit::uninit();unsafe{ crate::detail::__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKF7IntViewvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(::cc_std::std::unique_ptr::as_ptr(&raw_any_invocable)as*mut _,out.as_mut_ptr()) };unsafe{ out.assume_init() } }) },),::any_invocable::AnyInvocableAbi<dyn::core::ops::Fn()->crate::IntView<'static>+::core::marker::Send+::core::marker::Sync+'static>,|__crubit_return_abi_buffer|{ crate::detail::__rust_thunk___Z17MakeIntViewGetterv(__crubit_return_abi_buffer,); })
    }
}

/// As above, with the view nested in another callable.
///
/// # Safety
///
/// The returned callable's results have a lifetime that cannot be written in C++ (lifetimes cannot appear inside a callable signature), so they are bound as `'static`. They may borrow from the callable itself or from other data; the caller must ensure that each result does not outlive what it borrows from.
#[inline(always)]
pub unsafe fn MakeNestedIntViewGetter() -> ::alloc::boxed::Box<
    dyn ::core::ops::Fn() -> ::alloc::boxed::Box<
            dyn ::core::ops::Fn() -> crate::IntView<'static>
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        > + ::core::marker::Send
        + ::core::marker::Sync
        + 'static,
> {
    unsafe {
        ::crubit_support::bridge::unstable_return!(@::any_invocable::AnyInvocableAbi::<dyn::core::ops::Fn()->::alloc::boxed::Box<dyn::core::ops::Fn()->crate::IntView<'static>+::core::marker::Send+::core::marker::Sync+'static>+::core::marker::Send+::core::marker::Sync+'static>::new(::alloc::boxed::Box::new(||->::alloc::boxed::Box<dyn::core::ops::Fn()->crate::IntView<'static>+::core::marker::Send+::core::marker::Sync+'static>{ ::core::panic!("moved-from value") }),|raw_any_invocable: ::cc_std::std::unique_ptr<::any_invocable::RawAnyInvocable>|->::alloc::boxed::Box<dyn::core::ops::Fn()->::alloc::boxed::Box<dyn::core::ops::Fn()->crate::IntView<'static>+::core::marker::Send+::core::marker::Sync+'static>+::core::marker::Send+::core::marker::Sync+'static>{ ::alloc::boxed::Box::new(move||->::alloc::boxed::Box<dyn::core::ops::Fn()->crate::IntView<'static>+::core::marker::Send+::core::marker::Sync+'static>{ ::crubit_support::bridge::unstable_return!(@::any_invocable::AnyInvocableAbi::<dyn::core::ops::Fn()->crate::IntView<'static>+::core::marker::Send+::core::marker::Sync+'static>::new(::alloc::boxed::Box::new(||->crate::IntView<'static>{ ::core::panic!("moved-from value") }),|raw_any_invocable: ::cc_std::std::unique_ptr<::any_invocable::RawAnyInvocable>|->::alloc::boxed::Box<dyn::core::ops::Fn()->crate::IntView<'static>+::core::marker::Send+::core::marker::Sync+'static>{ ::alloc::boxed::Box::new(move||->crate::IntView<'static>{ let mut out=::core::mem::MaybeUninit::uninit();unsafe{ crate::detail::__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKF7IntViewvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(::cc_std::std::unique_ptr::as_ptr(&raw_any_invocable)as*mut _,out.as_mut_ptr()) };unsafe{ out.assume_init() } }) },),::any_invocable::AnyInvocableAbi<dyn::core::ops::Fn()->crate::IntView<'static>+::core::marker::Send+::core::marker::Sync+'static>,|out|{ unsafe{ crate::detail::__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFNS0_IKF7IntViewvEEEvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(::cc_std::std::unique_ptr::as_ptr(&raw_any_invocable)as*mut _,out) } }) }) },),::any_invocable::AnyInvocableAbi<dyn::core::ops::Fn()->::alloc::boxed::Box<dyn::core::ops::Fn()->crate::IntView<'static>+::core::marker::Send+::core::marker::Sync+'static>+::core::marker::Send+::core::marker::Sync+'static>,|__crubit_return_abi_buffer|{ crate::detail::__rust_thunk___Z23MakeNestedIntViewGetterv(__crubit_return_abi_buffer,); })
    }
}

/// The view is an input of the returned callable: the Rust caller supplies a
/// `IntView<'static>`, so this stays safe.
#[inline(always)]
pub fn MakeIntViewReader() -> ::alloc::boxed::Box<
    dyn ::core::ops::Fn(crate::IntView<'static>) -> ::ffi_11::c_int
        + ::core::marker::Send
        + ::core::marker::Sync
        + 'static,
> {
    unsafe {
        ::crubit_support::bridge::unstable_return!(@::any_invocable::AnyInvocableAbi::<dyn::core::ops::Fn(crate::IntView<'static>)->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>::new(::alloc::boxed::Box::new(|_: crate::IntView<'static>|->::ffi_11::c_int{ ::core::panic!("moved-from value") }),|raw_any_invocable: ::cc_std::std::unique_ptr<::any_invocable::RawAnyInvocable>|->::alloc::boxed::Box<dyn::core::ops::Fn(crate::IntView<'static>)->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>{ ::alloc::boxed::Box::new(move|param_0: crate::IntView<'static>|->::ffi_11::c_int{ unsafe{ crate::detail::__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFi7IntViewEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(::cc_std::std::unique_ptr::as_ptr(&raw_any_invocable)as*mut _,::core::mem::MaybeUninit::new(param_0).as_mut_ptr()) } }) },),::any_invocable::AnyInvocableAbi<dyn::core::ops::Fn(crate::IntView<'static>)->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>,|__crubit_return_abi_buffer|{ crate::detail::__rust_thunk___Z17MakeIntViewReaderv(__crubit_return_abi_buffer,); })
    }
}

/// A callable that returns no view stays safe.
#[inline(always)]
pub fn MakeIntGetter() -> ::alloc::boxed::Box<
    dyn ::core::ops::Fn() -> ::ffi_11::c_int
        + ::core::marker::Send
        + ::core::marker::Sync
        + 'static,
> {
    unsafe {
        ::crubit_support::bridge::unstable_return!(@::any_invocable::AnyInvocableAbi::<dyn::core::ops::Fn()->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>::new(::alloc::boxed::Box::new(||->::ffi_11::c_int{ ::core::panic!("moved-from value") }),|raw_any_invocable: ::cc_std::std::unique_ptr<::any_invocable::RawAnyInvocable>|->::alloc::boxed::Box<dyn::core::ops::Fn()->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>{ ::alloc::boxed::Box::new(move||->::ffi_11::c_int{ unsafe{ crate::detail::__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFivEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(::cc_std::std::unique_ptr::as_ptr(&raw_any_invocable)as*mut _) } }) },),::any_invocable::AnyInvocableAbi<dyn::core::ops::Fn()->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>,|__crubit_return_abi_buffer|{ crate::detail::__rust_thunk___Z13MakeIntGetterv(__crubit_return_abi_buffer,); })
    }
}

/// The returned callable takes a reference and returns a view of it. The
/// reference parameter is bound as a raw pointer, so nothing ties the view to
/// it, and the function must be `unsafe`.
///
/// # Safety
///
/// The returned callable's results have a lifetime that cannot be written in C++ (lifetimes cannot appear inside a callable signature), so they are bound as `'static`. They may borrow from the callable itself or from other data; the caller must ensure that each result does not outlive what it borrows from.
#[inline(always)]
pub unsafe fn MakeViewOf() -> ::alloc::boxed::Box<
    dyn ::core::ops::Fn(*const ::ffi_11::c_int) -> crate::IntView<'static>
        + ::core::marker::Send
        + ::core::marker::Sync
        + 'static,
> {
    unsafe {
        ::crubit_support::bridge::unstable_return!(@::any_invocable::AnyInvocableAbi::<dyn::core::ops::Fn(*const::ffi_11::c_int)->crate::IntView<'static>+::core::marker::Send+::core::marker::Sync+'static>::new(::alloc::boxed::Box::new(|_: *const::ffi_11::c_int|->crate::IntView<'static>{ ::core::panic!("moved-from value") }),|raw_any_invocable: ::cc_std::std::unique_ptr<::any_invocable::RawAnyInvocable>|->::alloc::boxed::Box<dyn::core::ops::Fn(*const::ffi_11::c_int)->crate::IntView<'static>+::core::marker::Send+::core::marker::Sync+'static>{ ::alloc::boxed::Box::new(move|param_0: *const::ffi_11::c_int|->crate::IntView<'static>{ let mut out=::core::mem::MaybeUninit::uninit();unsafe{ crate::detail::__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKF7IntViewRKiEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(::cc_std::std::unique_ptr::as_ptr(&raw_any_invocable)as*mut _,param_0,out.as_mut_ptr()) };unsafe{ out.assume_init() } }) },),::any_invocable::AnyInvocableAbi<dyn::core::ops::Fn(*const::ffi_11::c_int)->crate::IntView<'static>+::core::marker::Send+::core::marker::Sync+'static>,|__crubit_return_abi_buffer|{ crate::detail::__rust_thunk___Z10MakeViewOfv(__crubit_return_abi_buffer,); })
    }
}

/// A method that returns a callable whose results borrow from the object.
#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "13IntViewSource"]
#[repr(C, align(4))]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=IntViewSource")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct IntViewSource {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
    /// Reason for representing this field as a blob of bytes:
    /// Types of non-public C++ fields can be elided away
    pub(crate) value_: [::core::mem::MaybeUninit<u8>; 4],
}
/// Cannot infer `Send` because:
/// * field `value_` is represented as opaque bytes
impl !Send for IntViewSource {}
/// Cannot infer `Sync` because:
/// * field `value_` is represented as opaque bytes
impl !Sync for IntViewSource {}
unsafe impl ::cxx::ExternType for IntViewSource {
    type Id = ::cxx::type_id!("IntViewSource");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("IntViewSource"), crate::IntViewSource);
impl IntViewSource {
    /// The function must be `unsafe`, as for `MakeIntViewGetter`.
    ///
    /// # Safety
    ///
    /// The returned callable's results have a lifetime that cannot be written in C++ (lifetimes cannot appear inside a callable signature), so they are bound as `'static`. They may borrow from the callable itself or from other data; the caller must ensure that each result does not outlive what it borrows from.
    #[inline(always)]
    pub unsafe fn Getter<'__this>(
        &'__this self,
    ) -> ::alloc::boxed::Box<
        dyn ::core::ops::Fn() -> crate::IntView<'static>
            + ::core::marker::Send
            + ::core::marker::Sync
            + 'static,
    > {
        unsafe { self::int_view_source::Getter(self) }
    }
}

impl From<::ffi_11::c_int> for IntViewSource {
    #[inline(always)]
    fn from(args: ::ffi_11::c_int) -> Self {
        let mut value = args;
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN13IntViewSourceC1Ei(&raw mut tmp as *mut _, value);
            tmp.assume_init()
        }
    }
}
impl ::ctor::CtorNew<::ffi_11::c_int> for IntViewSource {
    type CtorType = Self;
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: ::ffi_11::c_int) -> Self::CtorType {
        <Self as From<::ffi_11::c_int>>::from(args)
    }
}

pub mod int_view_source {
    /// The function must be `unsafe`, as for `MakeIntViewGetter`.
    ///
    /// # Safety
    ///
    /// The returned callable's results have a lifetime that cannot be written in C++ (lifetimes cannot appear inside a callable signature), so they are bound as `'static`. They may borrow from the callable itself or from other data; the caller must ensure that each result does not outlive what it borrows from.
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub unsafe fn Getter<'__this>(
        __this: &'__this crate::IntViewSource,
    ) -> ::alloc::boxed::Box<
        dyn ::core::ops::Fn() -> crate::IntView<'static>
            + ::core::marker::Send
            + ::core::marker::Sync
            + 'static,
    > {
        unsafe {
            ::crubit_support::bridge::unstable_return!(@::any_invocable::AnyInvocableAbi::<dyn::core::ops::Fn()->crate::IntView<'static>+::core::marker::Send+::core::marker::Sync+'static>::new(::alloc::boxed::Box::new(||->crate::IntView<'static>{ ::core::panic!("moved-from value") }),|raw_any_invocable: ::cc_std::std::unique_ptr<::any_invocable::RawAnyInvocable>|->::alloc::boxed::Box<dyn::core::ops::Fn()->crate::IntView<'static>+::core::marker::Send+::core::marker::Sync+'static>{ ::alloc::boxed::Box::new(move||->crate::IntView<'static>{ let mut out=::core::mem::MaybeUninit::uninit();unsafe{ crate::detail::__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKF7IntViewvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(::cc_std::std::unique_ptr::as_ptr(&raw_any_invocable)as*mut _,out.as_mut_ptr()) };unsafe{ out.assume_init() } }) },),::any_invocable::AnyInvocableAbi<dyn::core::ops::Fn()->crate::IntView<'static>+::core::marker::Send+::core::marker::Sync+'static>,|__crubit_return_abi_buffer|{ crate::detail::__rust_thunk___ZNK13IntViewSource6GetterEv(__crubit_return_abi_buffer,__this); })
        }
    }
}

/// Class template instantiations that aren't named by a C++ type alias.
pub mod zz_template_instantiations {
    // error: class `absl::internal_any_invocable::CoreImpl<false, class IntView>` could not be bound
    //   crubit.rs/errors/unknown_target: the type is defined in
    //     third_party/absl/functional/internal/any_invocable.h
    //   which is not a public header of any Crubit-enabled target that
    //     //rs_bindings_from_cc/test/assume_lifetimes:callable_return
    //   depends on directly. Either enable Crubit on the library that provides the header,
    //   add that library as a direct dependency (and `#include` the header directly),
    //   or move the type to a public header.
    //   template instantiation is not yet supported

    // error: class `absl::internal_any_invocable::CoreImpl<false, class IntView, const int &>` could not be bound
    //   crubit.rs/errors/unknown_target: the type is defined in
    //     third_party/absl/functional/internal/any_invocable.h
    //   which is not a public header of any Crubit-enabled target that
    //     //rs_bindings_from_cc/test/assume_lifetimes:callable_return
    //   depends on directly. Either enable Crubit on the library that provides the header,
    //   add that library as a direct dependency (and `#include` the header directly),
    //   or move the type to a public header.
    //   template instantiation is not yet supported

    // error: class `absl::internal_any_invocable::CoreImpl<false, class absl::AnyInvocable<class IntView () const>>` could not be bound
    //   crubit.rs/errors/unknown_target: the type is defined in
    //     third_party/absl/functional/internal/any_invocable.h
    //   which is not a public header of any Crubit-enabled target that
    //     //rs_bindings_from_cc/test/assume_lifetimes:callable_return
    //   depends on directly. Either enable Crubit on the library that provides the header,
    //   add that library as a direct dependency (and `#include` the header directly),
    //   or move the type to a public header.
    //   template instantiation is not yet supported

    // error: class `absl::internal_any_invocable::CoreImpl<false, int, class IntView>` could not be bound
    //   crubit.rs/errors/unknown_target: the type is defined in
    //     third_party/absl/functional/internal/any_invocable.h
    //   which is not a public header of any Crubit-enabled target that
    //     //rs_bindings_from_cc/test/assume_lifetimes:callable_return
    //   depends on directly. Either enable Crubit on the library that provides the header,
    //   add that library as a direct dependency (and `#include` the header directly),
    //   or move the type to a public header.
    //   template instantiation is not yet supported

    // error: class `absl::internal_any_invocable::CoreImpl<false, int>` could not be bound
    //   crubit.rs/errors/unknown_target: the type is defined in
    //     third_party/absl/functional/internal/any_invocable.h
    //   which is not a public header of any Crubit-enabled target that
    //     //rs_bindings_from_cc/test/assume_lifetimes:callable_return
    //   depends on directly. Either enable Crubit on the library that provides the header,
    //   add that library as a direct dependency (and `#include` the header directly),
    //   or move the type to a public header.
    //   template instantiation is not yet supported
}
mod detail {
    #[allow(unused_imports)]
    use super::*;
    unsafe extern "C" {
        pub(crate) unsafe fn __rust_thunk___ZN7IntViewC1ERKi<'a>(
            __this: *mut ::core::ffi::c_void,
            value: &'a ::ffi_11::c_int,
        );
        pub(crate) unsafe fn __rust_thunk___ZNK7IntView3GetEv<'__this, 'a>(
            __this: &'__this crate::IntView<'a>,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___Z17MakeIntViewGetterv(
            __return_abi_buffer: *mut ::core::ffi::c_uchar,
        );
        pub(crate) unsafe fn __rust_thunk___Z23MakeNestedIntViewGetterv(
            __return_abi_buffer: *mut ::core::ffi::c_uchar,
        );
        pub(crate) unsafe fn __rust_thunk___Z17MakeIntViewReaderv(
            __return_abi_buffer: *mut ::core::ffi::c_uchar,
        );
        pub(crate) unsafe fn __rust_thunk___Z13MakeIntGetterv(
            __return_abi_buffer: *mut ::core::ffi::c_uchar,
        );
        pub(crate) unsafe fn __rust_thunk___Z10MakeViewOfv(
            __return_abi_buffer: *mut ::core::ffi::c_uchar,
        );
        pub(crate) unsafe fn __rust_thunk___ZN13IntViewSourceC1Ei(
            __this: *mut ::core::ffi::c_void,
            value: ::ffi_11::c_int,
        );
        pub(crate) unsafe fn __rust_thunk___ZNK13IntViewSource6GetterEv<'__this>(
            __return_abi_buffer: *mut ::core::ffi::c_uchar,
            __this: &'__this crate::IntViewSource,
        );
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKF7IntViewRKiEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
        f: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn(*const ::ffi_11::c_int) -> crate::IntView<'static>
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        >,
        param_0: *const ::ffi_11::c_int,
        out: *mut crate::IntView<'static>,
    ) {
        unsafe {
            out.write((unsafe { &*f })(param_0));
        }
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_manager___CcTemplateInstN4absl12AnyInvocableIKF7IntViewRKiEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
        operation: ::dyn_callable_rs::FunctionToCall,
        from: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn(*const ::ffi_11::c_int) -> crate::IntView<'static>
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        >,
        to: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn(*const ::ffi_11::c_int) -> crate::IntView<'static>
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        >,
    ) {
        unsafe {
            ::dyn_callable_rs::manager(operation, from, to);
        }
    }
    unsafe extern "C" {
        pub(crate) unsafe fn __crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKF7IntViewRKiEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
            f: *mut ::any_invocable::RawAnyInvocable,
            param_0: *const ::ffi_11::c_int,
            out: *mut crate::IntView<'static>,
        );
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKF7IntViewvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
        f: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn() -> crate::IntView<'static>
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        >,
        out: *mut crate::IntView<'static>,
    ) {
        unsafe {
            out.write((unsafe { &*f })());
        }
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_manager___CcTemplateInstN4absl12AnyInvocableIKF7IntViewvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
        operation: ::dyn_callable_rs::FunctionToCall,
        from: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn() -> crate::IntView<'static>
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        >,
        to: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn() -> crate::IntView<'static>
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        >,
    ) {
        unsafe {
            ::dyn_callable_rs::manager(operation, from, to);
        }
    }
    unsafe extern "C" {
        pub(crate) unsafe fn __crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKF7IntViewvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
            f: *mut ::any_invocable::RawAnyInvocable,
            out: *mut crate::IntView<'static>,
        );
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKFNS0_IKF7IntViewvEEEvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
        f: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn() -> ::alloc::boxed::Box<
                    dyn ::core::ops::Fn() -> crate::IntView<'static>
                        + ::core::marker::Send
                        + ::core::marker::Sync
                        + 'static,
                > + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        >,
        bridge_buffer: *mut ::core::ffi::c_uchar,
    ) {
        unsafe {
            ::crubit_support::bridge::internal::encode(
                ::any_invocable::AnyInvocableAbi::<
                    dyn ::core::ops::Fn() -> crate::IntView<'static>
                        + ::core::marker::Send
                        + ::core::marker::Sync
                        + 'static,
                >::new(
                    ::alloc::boxed::Box::new(|| -> crate::IntView<'static> {
                        ::core::panic!("moved-from value")
                    }),
                    |raw_any_invocable: ::cc_std::std::unique_ptr<
                        ::any_invocable::RawAnyInvocable,
                    >|
                     -> ::alloc::boxed::Box<
                        dyn ::core::ops::Fn() -> crate::IntView<'static>
                            + ::core::marker::Send
                            + ::core::marker::Sync
                            + 'static,
                    > {
                        ::alloc::boxed::Box::new(move || -> crate::IntView<'static> {
                            let mut out = ::core::mem::MaybeUninit::uninit();
                            unsafe {
                                crate::detail::__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKF7IntViewvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(::cc_std::std::unique_ptr::as_ptr(&raw_any_invocable)as*mut _,out.as_mut_ptr())
                            };
                            unsafe { out.assume_init() }
                        })
                    },
                ),
                bridge_buffer,
                (unsafe { &*f })(),
            )
        };
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_manager___CcTemplateInstN4absl12AnyInvocableIKFNS0_IKF7IntViewvEEEvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
        operation: ::dyn_callable_rs::FunctionToCall,
        from: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn() -> ::alloc::boxed::Box<
                    dyn ::core::ops::Fn() -> crate::IntView<'static>
                        + ::core::marker::Send
                        + ::core::marker::Sync
                        + 'static,
                > + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        >,
        to: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn() -> ::alloc::boxed::Box<
                    dyn ::core::ops::Fn() -> crate::IntView<'static>
                        + ::core::marker::Send
                        + ::core::marker::Sync
                        + 'static,
                > + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        >,
    ) {
        unsafe {
            ::dyn_callable_rs::manager(operation, from, to);
        }
    }
    unsafe extern "C" {
        pub(crate) unsafe fn __crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFNS0_IKF7IntViewvEEEvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
            f: *mut ::any_invocable::RawAnyInvocable,
            out: *mut ::core::ffi::c_uchar,
        );
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKFi7IntViewEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
        f: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn(crate::IntView<'static>) -> ::ffi_11::c_int
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        >,
        param_0: *mut crate::IntView<'static>,
    ) -> ::ffi_11::c_int {
        let param_0 = unsafe { ::core::ptr::read(param_0) };
        (unsafe { &*f })(param_0)
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_manager___CcTemplateInstN4absl12AnyInvocableIKFi7IntViewEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
        operation: ::dyn_callable_rs::FunctionToCall,
        from: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn(crate::IntView<'static>) -> ::ffi_11::c_int
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        >,
        to: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn(crate::IntView<'static>) -> ::ffi_11::c_int
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        >,
    ) {
        unsafe {
            ::dyn_callable_rs::manager(operation, from, to);
        }
    }
    unsafe extern "C" {
        pub(crate) unsafe fn __crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFi7IntViewEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
            f: *mut ::any_invocable::RawAnyInvocable,
            param_0: *mut crate::IntView<'static>,
        ) -> ::ffi_11::c_int;
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKFivEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
        f: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn() -> ::ffi_11::c_int
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        >,
    ) -> ::ffi_11::c_int {
        (unsafe { &*f })()
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_manager___CcTemplateInstN4absl12AnyInvocableIKFivEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
        operation: ::dyn_callable_rs::FunctionToCall,
        from: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn() -> ::ffi_11::c_int
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        >,
        to: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn() -> ::ffi_11::c_int
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        >,
    ) {
        unsafe {
            ::dyn_callable_rs::manager(operation, from, to);
        }
    }
    unsafe extern "C" {
        pub(crate) unsafe fn __crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFivEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
            f: *mut ::any_invocable::RawAnyInvocable,
        ) -> ::ffi_11::c_int;
    }
}

const _: () = {
    assert!(::core::mem::size_of::<crate::IntView>() == 8);
    assert!(::core::mem::align_of::<crate::IntView>() == 8);
    static_assertions::assert_impl_all!(crate::IntView<'static>: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::IntView<'static>: Drop);
    assert!(::core::mem::offset_of!(crate::IntView, value_) == 0);
    assert!(::core::mem::size_of::<crate::IntViewSource>() == 4);
    assert!(::core::mem::align_of::<crate::IntViewSource>() == 4);
    static_assertions::assert_impl_all!(crate::IntViewSource: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::IntViewSource: Drop);
    assert!(::core::mem::offset_of!(crate::IntViewSource, value_) == 0);
};
