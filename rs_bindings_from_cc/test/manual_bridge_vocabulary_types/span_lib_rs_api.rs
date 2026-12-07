// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated Rust bindings for the following C++ target:
// //rs_bindings_from_cc/test/manual_bridge_vocabulary_types:span_lib

#![rustfmt::skip]
#![feature(cfi_encoding, custom_inner_attributes, impl_trait_in_assoc_type, negative_impls)]
#![allow(stable_features)]
#![allow(improper_ctypes)]
#![allow(nonstandard_style)]
#![allow(unused)]
#![allow(deprecated)]
#![allow(unknown_lints, suspicious_runtime_symbol_definitions)]
#![deny(warnings)]
/// Not Rust-movable: destructor is user-provided; annotate the type with CRUBIT_UNSAFE_BITWISE_RELOCATABLE if a memcpy move is sound
#[::ctor::recursively_pinned(PinnedDrop)]
#[cfi_encoding = "10NonTrivial"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=NonTrivial")]
pub struct NonTrivial {
    pub num: usize,
}
unsafe impl ::cxx::ExternType for NonTrivial {
    type Id = ::cxx::type_id!("NonTrivial");
    type Kind = ::cxx::kind::Opaque;
}
forward_declare::unsafe_define!(forward_declare::symbol!("NonTrivial"), crate::NonTrivial);

impl ::ctor::CtorNew<()> for NonTrivial {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: ()) -> Self::CtorType {
        unsafe {
            ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                let () = args;
                crate::detail::__rust_thunk___ZN10NonTrivialC1Ev(
                    __crubit_dest as *mut ::core::ffi::c_void,
                );
            })
        }
    }
}

impl<'__param_0> ::ctor::CtorNew<&'__param_0 Self> for NonTrivial {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: &'__param_0 Self) -> Self::CtorType {
        unsafe {
            ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                let mut __param_0 = args;
                crate::detail::__rust_thunk___ZN10NonTrivialC1ERKS_(
                    __crubit_dest as *mut ::core::ffi::c_void,
                    __param_0,
                );
            })
        }
    }
}
impl<'__param_0> ::ctor::CtorNew<(&'__param_0 Self,)> for NonTrivial {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: (&'__param_0 Self,)) -> Self::CtorType {
        let (arg,) = args;
        <Self as ::ctor::CtorNew<&'__param_0 Self>>::ctor_new(arg)
    }
}

impl<'__param_0> ::ctor::Assign<&'__param_0 Self> for NonTrivial {
    #[inline(always)]
    fn assign<'__this>(self: ::core::pin::Pin<&'__this mut Self>, __param_0: &'__param_0 Self) {
        unsafe {
            crate::detail::__rust_thunk___ZN10NonTrivialaSERKS_(self, __param_0);
        }
    }
}

impl ::ctor::PinnedDrop for NonTrivial {
    #[inline(always)]
    unsafe fn pinned_drop<'__this>(self: ::core::pin::Pin<&'__this mut Self>) {
        unsafe { crate::detail::__rust_thunk___ZN10NonTrivialD1Ev(self) }
    }
}

#[inline(always)]
pub fn TruncateSpanMut<'span>(
    span: ::_y__y_third_party_y_absl_y_types_x_span::absl::SpanMut<'span, ::ffi_11::c_int>,
    len: usize,
) -> ::_y__y_third_party_y_absl_y_types_x_span::absl::SpanMut<'span, ::ffi_11::c_int> {
    let mut span = ::core::mem::MaybeUninit::new(span);
    unsafe {
        let mut __crubit_return = ::core::mem::MaybeUninit::<
            ::_y__y_third_party_y_absl_y_types_x_span::absl::SpanMut<'span, ::ffi_11::c_int>,
        >::uninit();
        crate::detail::__rust_thunk___Z15TruncateSpanMutN4absl4SpanIiEEm(
            &raw mut __crubit_return as *mut ::core::ffi::c_void,
            span.as_mut_ptr(),
            len,
        );
        __crubit_return.assume_init()
    }
}

#[inline(always)]
pub fn TruncateSpan<'span>(
    span: ::_y__y_third_party_y_absl_y_types_x_span::absl::Span<'span, ::ffi_11::c_int>,
    len: usize,
) -> ::_y__y_third_party_y_absl_y_types_x_span::absl::Span<'span, ::ffi_11::c_int> {
    let mut span = ::core::mem::MaybeUninit::new(span);
    unsafe {
        let mut __crubit_return = ::core::mem::MaybeUninit::<
            ::_y__y_third_party_y_absl_y_types_x_span::absl::Span<'span, ::ffi_11::c_int>,
        >::uninit();
        crate::detail::__rust_thunk___Z12TruncateSpanN4absl4SpanIKiEEm(
            &raw mut __crubit_return as *mut ::core::ffi::c_void,
            span.as_mut_ptr(),
            len,
        );
        __crubit_return.assume_init()
    }
}

#[inline(always)]
pub fn MakeNonTrivial<'span>(
    span: ::_y__y_third_party_y_absl_y_types_x_span::absl::Span<'span, ::ffi_11::c_int>,
) -> ::ctor::Ctor![crate::NonTrivial] {
    unsafe {
        ::ctor::FnCtor::new(move |__crubit_dest: *mut crate::NonTrivial| {
            let mut span = ::core::mem::MaybeUninit::new(span);
            crate::detail::__rust_thunk___Z14MakeNonTrivialN4absl4SpanIKiEE(
                __crubit_dest as *mut ::core::ffi::c_void,
                span.as_mut_ptr(),
            );
        })
    }
}

/// Cannot easily construct such a span, but it at least receives bindings.
#[inline(always)]
pub fn TruncateSpanNonTrivialMut<'span>(
    span: ::_y__y_third_party_y_absl_y_types_x_span::absl::SpanMut<'span, crate::NonTrivial>,
    len: usize,
) -> ::_y__y_third_party_y_absl_y_types_x_span::absl::SpanMut<'span, crate::NonTrivial> {
    let mut span = ::core::mem::MaybeUninit::new(span);
    unsafe {
        let mut __crubit_return = ::core::mem::MaybeUninit::<
            ::_y__y_third_party_y_absl_y_types_x_span::absl::SpanMut<'span, crate::NonTrivial>,
        >::uninit();
        crate::detail::__rust_thunk___Z25TruncateSpanNonTrivialMutN4absl4SpanI10NonTrivialEEm(
            &raw mut __crubit_return as *mut ::core::ffi::c_void,
            span.as_mut_ptr(),
            len,
        );
        __crubit_return.assume_init()
    }
}

#[inline(always)]
pub fn TruncateSpanNonTrivial<'span>(
    span: ::_y__y_third_party_y_absl_y_types_x_span::absl::Span<'span, crate::NonTrivial>,
    len: usize,
) -> ::_y__y_third_party_y_absl_y_types_x_span::absl::Span<'span, crate::NonTrivial> {
    let mut span = ::core::mem::MaybeUninit::new(span);
    unsafe {
        let mut __crubit_return = ::core::mem::MaybeUninit::<
            ::_y__y_third_party_y_absl_y_types_x_span::absl::Span<'span, crate::NonTrivial>,
        >::uninit();
        crate::detail::__rust_thunk___Z22TruncateSpanNonTrivialN4absl4SpanIK10NonTrivialEEm(
            &raw mut __crubit_return as *mut ::core::ffi::c_void,
            span.as_mut_ptr(),
            len,
        );
        __crubit_return.assume_init()
    }
}

/// # Safety
///
/// To call a function that accepts this type, you must uphold these requirements:
/// * Document why the following public unsafe fields of this type cannot be misused by callee:
///   * `span`: type __CcTemplateInstN4absl4SpanIKiEE has 1 lifetime parameter, but 0 were provided; callers must ensure that arguments have the appropriate lifetime
#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "19StructWithSpanField"]
#[repr(C, align(8))]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=StructWithSpanField")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct StructWithSpanField {
    /// Reason for representing this field as a blob of bytes:
    /// Fields of type `absl::Span<const int>` with an elided lifetime are not yet supported (b/576904034); annotate the struct with `$lifetime_params("a")` and the field type with `$a` (or `$static`) from `//support:lifetime_annotations`
    pub(crate) span: [::core::mem::MaybeUninit<u8>; 16],
    pub other: ::ffi_11::c_int,
}
/// Cannot infer `Send` because:
/// * field `span` is represented as opaque bytes
impl !Send for StructWithSpanField {}
/// Cannot infer `Sync` because:
/// * field `span` is represented as opaque bytes
impl !Sync for StructWithSpanField {}
unsafe impl ::cxx::ExternType for StructWithSpanField {
    type Id = ::cxx::type_id!("StructWithSpanField");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("StructWithSpanField"),
    crate::StructWithSpanField
);

impl Default for StructWithSpanField {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN19StructWithSpanFieldC1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "36StructWithLifetimeAnnotatedSpanField"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=StructWithLifetimeAnnotatedSpanField")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct StructWithLifetimeAnnotatedSpanField<'a> {
    pub span: ::_y__y_third_party_y_absl_y_types_x_span::absl::Span<'a, ::ffi_11::c_int>,
    pub other: ::ffi_11::c_int,
    __marker_a: ::core::marker::PhantomData<fn(&'a ()) -> &'a ()>,
}
unsafe impl<'a> ::cxx::ExternType for StructWithLifetimeAnnotatedSpanField<'a> {
    type Id = ::cxx::type_id!("StructWithLifetimeAnnotatedSpanField");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("StructWithLifetimeAnnotatedSpanField"),
    crate::StructWithLifetimeAnnotatedSpanField<'_>
);

impl<'a> Default for StructWithLifetimeAnnotatedSpanField<'a> {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN36StructWithLifetimeAnnotatedSpanFieldC1Ev(
                &raw mut tmp as *mut _,
            );
            tmp.assume_init()
        }
    }
}

mod detail {
    #[allow(unused_imports)]
    use super::*;
    unsafe extern "C" {
        pub(crate) unsafe fn __rust_thunk___ZN10NonTrivialC1Ev(__this: *mut ::core::ffi::c_void);
        pub(crate) unsafe fn __rust_thunk___ZN10NonTrivialC1ERKS_<'__param_0>(
            __this: *mut ::core::ffi::c_void,
            __param_0: &'__param_0 crate::NonTrivial,
        );
        pub(crate) unsafe fn __rust_thunk___ZN10NonTrivialaSERKS_<'__param_0, '__this>(
            __this: ::core::pin::Pin<&'__this mut crate::NonTrivial>,
            __param_0: &'__param_0 crate::NonTrivial,
        ) -> ::core::pin::Pin<&'__this mut crate::NonTrivial>;
        pub(crate) unsafe fn __rust_thunk___ZN10NonTrivialD1Ev<'__this>(
            __this: ::core::pin::Pin<&'__this mut crate::NonTrivial>,
        );
        pub(crate) unsafe fn __rust_thunk___Z15TruncateSpanMutN4absl4SpanIiEEm<'span>(
            __return: *mut ::core::ffi::c_void,
            span: *mut ::_y__y_third_party_y_absl_y_types_x_span::absl::SpanMut<
                'span,
                ::ffi_11::c_int,
            >,
            len: usize,
        );
        pub(crate) unsafe fn __rust_thunk___Z12TruncateSpanN4absl4SpanIKiEEm<'span>(
            __return: *mut ::core::ffi::c_void,
            span: *mut ::_y__y_third_party_y_absl_y_types_x_span::absl::Span<
                'span,
                ::ffi_11::c_int,
            >,
            len: usize,
        );
        pub(crate) unsafe fn __rust_thunk___Z14MakeNonTrivialN4absl4SpanIKiEE<'span>(
            __return: *mut ::core::ffi::c_void,
            span: *mut ::_y__y_third_party_y_absl_y_types_x_span::absl::Span<
                'span,
                ::ffi_11::c_int,
            >,
        );
        pub(crate) unsafe fn __rust_thunk___Z25TruncateSpanNonTrivialMutN4absl4SpanI10NonTrivialEEm<
            'span,
        >(
            __return: *mut ::core::ffi::c_void,
            span: *mut ::_y__y_third_party_y_absl_y_types_x_span::absl::SpanMut<
                'span,
                crate::NonTrivial,
            >,
            len: usize,
        );
        pub(crate) unsafe fn __rust_thunk___Z22TruncateSpanNonTrivialN4absl4SpanIK10NonTrivialEEm<
            'span,
        >(
            __return: *mut ::core::ffi::c_void,
            span: *mut ::_y__y_third_party_y_absl_y_types_x_span::absl::Span<
                'span,
                crate::NonTrivial,
            >,
            len: usize,
        );
        pub(crate) unsafe fn __rust_thunk___ZN19StructWithSpanFieldC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
        pub(crate) unsafe fn __rust_thunk___ZN36StructWithLifetimeAnnotatedSpanFieldC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
    }
}

const _: () = {
    assert!(::core::mem::size_of::<crate::NonTrivial>() == 8);
    assert!(::core::mem::align_of::<crate::NonTrivial>() == 8);
    static_assertions::assert_impl_all!(crate::NonTrivial: Drop);
    static_assertions::assert_not_impl_any!(crate::NonTrivial: Copy);
    assert!(::core::mem::offset_of!(crate::NonTrivial, num) == 0);
    static_assertions::assert_impl_all!(usize: Copy);
    assert!(::core::mem::size_of::<crate::StructWithSpanField>() == 24);
    assert!(::core::mem::align_of::<crate::StructWithSpanField>() == 8);
    static_assertions::assert_impl_all!(crate::StructWithSpanField: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::StructWithSpanField: Drop);
    assert!(::core::mem::offset_of!(crate::StructWithSpanField, span) == 0);
    assert!(::core::mem::offset_of!(crate::StructWithSpanField, other) == 16);
    assert!(::core::mem::size_of::<crate::StructWithLifetimeAnnotatedSpanField>() == 24);
    assert!(::core::mem::align_of::<crate::StructWithLifetimeAnnotatedSpanField>() == 8);
    static_assertions::assert_impl_all!(crate::StructWithLifetimeAnnotatedSpanField<'static>: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::StructWithLifetimeAnnotatedSpanField<'static>: Drop);
    assert!(::core::mem::offset_of!(crate::StructWithLifetimeAnnotatedSpanField, span) == 0);
    assert!(::core::mem::offset_of!(crate::StructWithLifetimeAnnotatedSpanField, other) == 16);
};
