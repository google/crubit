// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated Rust bindings for the following C++ target:
// //rs_bindings_from_cc/test/assume_lifetimes:callable_return_without_assume_lifetimes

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

/// This target does not use `assume_lifetimes`, but `IntView` comes from one
/// that does, so the returned callable's results are still bound as
/// `IntView<'static>`, and the function must be `unsafe`.
///
/// # Safety
///
/// The returned callable's results have a lifetime that cannot be written in C++ (lifetimes cannot appear inside a callable signature), so they are bound as `'static`. They may borrow from the callable itself or from other data; the caller must ensure that each result does not outlive what it borrows from.
#[inline(always)]
pub unsafe fn MakeIntViewGetterWithoutAssumeLifetimes() -> ::alloc::boxed::Box<dyn ::core::ops::Fn() -> ::_y__y_third_party_y_crubit_y_rs_bindings_from_cc_y_test_y_assume_lifetimes_x_callable_return::IntView<'static> + ::core::marker::Send + ::core::marker::Sync + 'static> {
    unsafe { ::crubit_support::bridge::unstable_return!(@::any_invocable::AnyInvocableAbi::<dyn::core::ops::Fn()->::_y__y_third_party_y_crubit_y_rs_bindings_from_cc_y_test_y_assume_lifetimes_x_callable_return::IntView<'static>+::core::marker::Send+::core::marker::Sync+'static>::new(::alloc::boxed::Box::new(||->::_y__y_third_party_y_crubit_y_rs_bindings_from_cc_y_test_y_assume_lifetimes_x_callable_return::IntView<'static>{ ::core::panic!("moved-from value") }),|raw_any_invocable: ::cc_std::std::unique_ptr<::any_invocable::RawAnyInvocable>|->::alloc::boxed::Box<dyn::core::ops::Fn()->::_y__y_third_party_y_crubit_y_rs_bindings_from_cc_y_test_y_assume_lifetimes_x_callable_return::IntView<'static>+::core::marker::Send+::core::marker::Sync+'static>{ ::alloc::boxed::Box::new(move||->::_y__y_third_party_y_crubit_y_rs_bindings_from_cc_y_test_y_assume_lifetimes_x_callable_return::IntView<'static>{ let mut out=::core::mem::MaybeUninit::uninit();unsafe{ crate::detail::__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKF7IntViewvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn_5fwithout_5fassume_5flifetimes(::cc_std::std::unique_ptr::as_ptr(&raw_any_invocable)as*mut _,out.as_mut_ptr()) };unsafe{ out.assume_init() } }) },),::any_invocable::AnyInvocableAbi<dyn::core::ops::Fn()->::_y__y_third_party_y_crubit_y_rs_bindings_from_cc_y_test_y_assume_lifetimes_x_callable_return::IntView<'static>+::core::marker::Send+::core::marker::Sync+'static>,|__crubit_return_abi_buffer|{ crate::detail::__rust_thunk___Z39MakeIntViewGetterWithoutAssumeLifetimesv(__crubit_return_abi_buffer,); }) }
}

/// `std::string_view` is not bound as `'static` here, so this stays safe.
#[inline(always)]
pub fn MakeStringViewGetterWithoutAssumeLifetimes() -> ::alloc::boxed::Box<
    dyn ::core::ops::Fn() -> ::cc_std::std::__u::raw_string_view
        + ::core::marker::Send
        + ::core::marker::Sync
        + 'static,
> {
    unsafe {
        ::crubit_support::bridge::unstable_return!(@::any_invocable::AnyInvocableAbi::<dyn::core::ops::Fn()->::cc_std::std::__u::raw_string_view+::core::marker::Send+::core::marker::Sync+'static>::new(::alloc::boxed::Box::new(||->::cc_std::std::__u::raw_string_view{ ::core::panic!("moved-from value") }),|raw_any_invocable: ::cc_std::std::unique_ptr<::any_invocable::RawAnyInvocable>|->::alloc::boxed::Box<dyn::core::ops::Fn()->::cc_std::std::__u::raw_string_view+::core::marker::Send+::core::marker::Sync+'static>{ ::alloc::boxed::Box::new(move||->::cc_std::std::__u::raw_string_view{ let mut out=::core::mem::MaybeUninit::uninit();unsafe{ crate::detail::__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFNSt3__u17basic_string_viewIcNS1_11char_traitsIcEEEEvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn_5fwithout_5fassume_5flifetimes(::cc_std::std::unique_ptr::as_ptr(&raw_any_invocable)as*mut _,out.as_mut_ptr()) };unsafe{ out.assume_init() } }) },),::any_invocable::AnyInvocableAbi<dyn::core::ops::Fn()->::cc_std::std::__u::raw_string_view+::core::marker::Send+::core::marker::Sync+'static>,|__crubit_return_abi_buffer|{ crate::detail::__rust_thunk___Z42MakeStringViewGetterWithoutAssumeLifetimesv(__crubit_return_abi_buffer,); })
    }
}

/// Class template instantiations that aren't named by a C++ type alias.
pub mod zz_template_instantiations {
    // error: class `absl::internal_any_invocable::CoreImpl<false, class IntView>` could not be bound
    //   crubit.rs/errors/unknown_target: the type is defined in
    //     third_party/absl/functional/internal/any_invocable.h
    //   which is not a public header of any Crubit-enabled target that
    //     //rs_bindings_from_cc/test/assume_lifetimes:callable_return_without_assume_lifetimes
    //   depends on directly. Either enable Crubit on the library that provides the header,
    //   add that library as a direct dependency (and `#include` the header directly),
    //   or move the type to a public header.
    //   template instantiation is not yet supported

    // error: class `absl::internal_any_invocable::CoreImpl<false, class std::basic_string_view<char, struct std::char_traits<char>>>` could not be bound
    //   crubit.rs/errors/unknown_target: the type is defined in
    //     third_party/absl/functional/internal/any_invocable.h
    //   which is not a public header of any Crubit-enabled target that
    //     //rs_bindings_from_cc/test/assume_lifetimes:callable_return_without_assume_lifetimes
    //   depends on directly. Either enable Crubit on the library that provides the header,
    //   add that library as a direct dependency (and `#include` the header directly),
    //   or move the type to a public header.
    //   template instantiation is not yet supported

    #[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
    #[cfi_encoding = "__CcTemplateInstNSt3__u16reverse_iteratorIPKcEE"]
    #[repr(C, align(8))]
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=std :: reverse_iterator < const char *>")]
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
    pub struct __CcTemplateInstNSt3__u16reverse_iteratorIPKcEE {
        __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
        /// Reason for representing this field as a blob of bytes:
        /// Types of non-public C++ fields can be elided away
        pub(crate) current: [::core::mem::MaybeUninit<u8>; 8],
    }
    /// Cannot infer `Send` because:
    /// * base class subobjects are not represented as Rust fields
    /// * field `current` is represented as opaque bytes
    impl !Send for __CcTemplateInstNSt3__u16reverse_iteratorIPKcEE {}
    /// Cannot infer `Sync` because:
    /// * base class subobjects are not represented as Rust fields
    /// * field `current` is represented as opaque bytes
    impl !Sync for __CcTemplateInstNSt3__u16reverse_iteratorIPKcEE {}
    forward_declare::unsafe_define!(
        forward_declare::symbol!("std :: reverse_iterator < const char *>"),
        crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorIPKcEE
    );
    impl __CcTemplateInstNSt3__u16reverse_iteratorIPKcEE {
        /// # Safety
        ///
        /// The caller must ensure that the following unsafe arguments are not misused by the function:
        /// * `__this`: raw pointer
        #[must_use]
        #[inline(always)]
        pub unsafe fn base(__this: *const Self) -> *const ::ffi_11::c_char {
            unsafe {
                crate::detail::__rust_thunk__f4dcfab0__ZNKSt3__u16reverse_iteratorIPKcE4baseEv(
                    __this,
                )
            }
        }
    }

    impl Default for __CcTemplateInstNSt3__u16reverse_iteratorIPKcEE {
        #[inline(always)]
        fn default() -> Self {
            let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
            unsafe {
                crate::detail::__rust_thunk__63437433__ZNSt3__u16reverse_iteratorIPKcEC1Ev(
                    &raw mut tmp as *mut _,
                );
                tmp.assume_init()
            }
        }
    }

    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `__x`: raw pointer
    impl ::ctor::UnsafeFrom<*const ::ffi_11::c_char>
        for __CcTemplateInstNSt3__u16reverse_iteratorIPKcEE
    {
        #[inline(always)]
        unsafe fn unsafe_from(args: *const ::ffi_11::c_char) -> Self {
            let mut __x = args;
            let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
            unsafe {
                crate::detail::__rust_thunk__74a275ba__ZNSt3__u16reverse_iteratorIPKcEC1ES2_(
                    &raw mut tmp as *mut _,
                    __x,
                );
                tmp.assume_init()
            }
        }
    }
    impl ::ctor::UnsafeCtorNew<*const ::ffi_11::c_char>
        for __CcTemplateInstNSt3__u16reverse_iteratorIPKcEE
    {
        type CtorType = Self;
        type Error = ::ctor::Infallible;
        #[inline(always)]
        unsafe fn ctor_new(args: *const ::ffi_11::c_char) -> Self::CtorType {
            unsafe { <Self as ::ctor::UnsafeFrom<*const ::ffi_11::c_char>>::unsafe_from(args) }
        }
    }

    #[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
    #[cfi_encoding = "__CcTemplateInstNSt3__u16reverse_iteratorIPKwEE"]
    #[repr(C, align(8))]
    #[cfg_attr(
        not(doc),
        doc = "CRUBIT_ANNOTATE: cpp_type=std :: reverse_iterator < const wchar_t *>"
    )]
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
    pub struct __CcTemplateInstNSt3__u16reverse_iteratorIPKwEE {
        __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
        /// Reason for representing this field as a blob of bytes:
        /// Types of non-public C++ fields can be elided away
        pub(crate) current: [::core::mem::MaybeUninit<u8>; 8],
    }
    /// Cannot infer `Send` because:
    /// * base class subobjects are not represented as Rust fields
    /// * field `current` is represented as opaque bytes
    impl !Send for __CcTemplateInstNSt3__u16reverse_iteratorIPKwEE {}
    /// Cannot infer `Sync` because:
    /// * base class subobjects are not represented as Rust fields
    /// * field `current` is represented as opaque bytes
    impl !Sync for __CcTemplateInstNSt3__u16reverse_iteratorIPKwEE {}
    forward_declare::unsafe_define!(
        forward_declare::symbol!("std :: reverse_iterator < const wchar_t *>"),
        crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorIPKwEE
    );

    impl Default for __CcTemplateInstNSt3__u16reverse_iteratorIPKwEE {
        #[inline(always)]
        fn default() -> Self {
            let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
            unsafe {
                crate::detail::__rust_thunk__63437433__ZNSt3__u16reverse_iteratorIPKwEC1Ev(
                    &raw mut tmp as *mut _,
                );
                tmp.assume_init()
            }
        }
    }
}
mod detail {
    #[allow(unused_imports)]
    use super::*;
    unsafe extern "C" {
        pub(crate) unsafe fn __rust_thunk___Z39MakeIntViewGetterWithoutAssumeLifetimesv(
            __return_abi_buffer: *mut ::core::ffi::c_uchar,
        );
        pub(crate) unsafe fn __rust_thunk___Z42MakeStringViewGetterWithoutAssumeLifetimesv(
            __return_abi_buffer: *mut ::core::ffi::c_uchar,
        );
        pub(crate) unsafe fn __rust_thunk__63437433__ZNSt3__u16reverse_iteratorIPKcEC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
        pub(crate) unsafe fn __rust_thunk__74a275ba__ZNSt3__u16reverse_iteratorIPKcEC1ES2_(
            __this: *mut ::core::ffi::c_void,
            __x: *const ::ffi_11::c_char,
        );
        pub(crate) unsafe fn __rust_thunk__f4dcfab0__ZNKSt3__u16reverse_iteratorIPKcE4baseEv(
            __this: *const crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorIPKcEE,
        ) -> *const ::ffi_11::c_char;
        pub(crate) unsafe fn __rust_thunk__63437433__ZNSt3__u16reverse_iteratorIPKwEC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKF7IntViewvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn_5fwithout_5fassume_5flifetimes(
        f: *mut::alloc::boxed::Box<dyn::core::ops::Fn()->::_y__y_third_party_y_crubit_y_rs_bindings_from_cc_y_test_y_assume_lifetimes_x_callable_return::IntView<'static>+::core::marker::Send+::core::marker::Sync+'static>,
        out: *mut::_y__y_third_party_y_crubit_y_rs_bindings_from_cc_y_test_y_assume_lifetimes_x_callable_return::IntView<'static>,
    ) {
        unsafe {
            out.write((unsafe { &*f })());
        }
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_manager___CcTemplateInstN4absl12AnyInvocableIKF7IntViewvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn_5fwithout_5fassume_5flifetimes(
        operation: ::dyn_callable_rs::FunctionToCall,
        from: *mut::alloc::boxed::Box<dyn::core::ops::Fn()->::_y__y_third_party_y_crubit_y_rs_bindings_from_cc_y_test_y_assume_lifetimes_x_callable_return::IntView<'static>+::core::marker::Send+::core::marker::Sync+'static>,
        to: *mut::alloc::boxed::Box<dyn::core::ops::Fn()->::_y__y_third_party_y_crubit_y_rs_bindings_from_cc_y_test_y_assume_lifetimes_x_callable_return::IntView<'static>+::core::marker::Send+::core::marker::Sync+'static>,
    ) {
        unsafe {
            ::dyn_callable_rs::manager(operation, from, to);
        }
    }
    unsafe extern "C" {
        pub(crate) unsafe fn __crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKF7IntViewvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn_5fwithout_5fassume_5flifetimes(
            f: *mut ::any_invocable::RawAnyInvocable,
            out: *mut::_y__y_third_party_y_crubit_y_rs_bindings_from_cc_y_test_y_assume_lifetimes_x_callable_return::IntView<'static>,
        );
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKFNSt3__u17basic_string_viewIcNS1_11char_traitsIcEEEEvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn_5fwithout_5fassume_5flifetimes(
        f: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn() -> ::cc_std::std::__u::raw_string_view
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        >,
        out: *mut ::cc_std::std::__u::raw_string_view,
    ) {
        unsafe {
            out.write((unsafe { &*f })());
        }
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_manager___CcTemplateInstN4absl12AnyInvocableIKFNSt3__u17basic_string_viewIcNS1_11char_traitsIcEEEEvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn_5fwithout_5fassume_5flifetimes(
        operation: ::dyn_callable_rs::FunctionToCall,
        from: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn() -> ::cc_std::std::__u::raw_string_view
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        >,
        to: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn() -> ::cc_std::std::__u::raw_string_view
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
        pub(crate) unsafe fn __crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFNSt3__u17basic_string_viewIcNS1_11char_traitsIcEEEEvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn_5fwithout_5fassume_5flifetimes(
            f: *mut ::any_invocable::RawAnyInvocable,
            out: *mut ::cc_std::std::__u::raw_string_view,
        );
    }
}

const _: () = {
    assert!(
        ::core::mem::size_of::<
            crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorIPKcEE,
        >() == 8
    );
    assert!(
        ::core::mem::align_of::<
            crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorIPKcEE,
        >() == 8
    );
    static_assertions::assert_impl_all!(crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorIPKcEE: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorIPKcEE: Drop);
    assert!(
        ::core::mem::offset_of!(
            crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorIPKcEE,
            current
        ) == 0
    );
    assert!(
        ::core::mem::size_of::<
            crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorIPKwEE,
        >() == 8
    );
    assert!(
        ::core::mem::align_of::<
            crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorIPKwEE,
        >() == 8
    );
    static_assertions::assert_impl_all!(crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorIPKwEE: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorIPKwEE: Drop);
    assert!(
        ::core::mem::offset_of!(
            crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorIPKwEE,
            current
        ) == 0
    );
};
