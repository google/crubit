// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated Rust bindings for the following C++ target:
// //rs_bindings_from_cc/test/assume_lifetimes:callable_param

#![rustfmt::skip]
#![feature(cfi_encoding, custom_inner_attributes, impl_trait_in_assoc_type, negative_impls)]
#![allow(stable_features)]
#![allow(improper_ctypes)]
#![allow(nonstandard_style)]
#![allow(unused)]
#![allow(deprecated)]
#![allow(unknown_lints, suspicious_runtime_symbol_definitions)]
#![deny(warnings)]
extern crate alloc;

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "8UnpinBox"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=UnpinBox")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct UnpinBox {
    pub value: ::ffi_11::c_int,
}
unsafe impl ::cxx::ExternType for UnpinBox {
    type Id = ::cxx::type_id!("UnpinBox");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("UnpinBox"), crate::UnpinBox);

impl Default for UnpinBox {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN8UnpinBoxC1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

/// Not Rust-movable: type is neither copyable nor movable
#[::ctor::recursively_pinned]
#[cfi_encoding = "15NonUnpinBuilder"]
#[repr(C, align(4))]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=NonUnpinBuilder")]
pub struct NonUnpinBuilder {
    __non_field_data: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 0],
    /// Reason for representing this field as a blob of bytes:
    /// Types of non-public C++ fields can be elided away
    pub(crate) value_: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 4],
}
/// Cannot infer `Send` because:
/// * field `value_` is represented as opaque bytes
impl !Send for NonUnpinBuilder {}
/// Cannot infer `Sync` because:
/// * field `value_` is represented as opaque bytes
impl !Sync for NonUnpinBuilder {}
unsafe impl ::cxx::ExternType for NonUnpinBuilder {
    type Id = ::cxx::type_id!("NonUnpinBuilder");
    type Kind = ::cxx::kind::Opaque;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("NonUnpinBuilder"),
    crate::NonUnpinBuilder
);
impl NonUnpinBuilder {
    #[inline(always)]
    pub fn SetValue<'__this>(self: ::core::pin::Pin<&'__this mut Self>, value: ::ffi_11::c_int) {
        unsafe { self::non_unpin_builder::SetValue(self, value) }
    }
    #[inline(always)]
    pub fn value<'__this>(&'__this self) -> ::ffi_11::c_int {
        unsafe { self::non_unpin_builder::value(self) }
    }
}

impl ::ctor::CtorNew<::ffi_11::c_int> for NonUnpinBuilder {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: ::ffi_11::c_int) -> Self::CtorType {
        unsafe {
            ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                let mut value = args;
                crate::detail::__rust_thunk___ZN15NonUnpinBuilderC1Ei(
                    __crubit_dest as *mut ::core::ffi::c_void,
                    value,
                );
            })
        }
    }
}
impl ::ctor::CtorNew<(::ffi_11::c_int,)> for NonUnpinBuilder {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: (::ffi_11::c_int,)) -> Self::CtorType {
        let (arg,) = args;
        <Self as ::ctor::CtorNew<::ffi_11::c_int>>::ctor_new(arg)
    }
}

pub mod non_unpin_builder {
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn SetValue<'__this>(
        __this: ::core::pin::Pin<&'__this mut crate::NonUnpinBuilder>,
        value: ::ffi_11::c_int,
    ) {
        unsafe { crate::detail::__rust_thunk___ZN15NonUnpinBuilder8SetValueEi(__this, value) }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn value<'__this>(__this: &'__this crate::NonUnpinBuilder) -> ::ffi_11::c_int {
        unsafe { crate::detail::__rust_thunk___ZNK15NonUnpinBuilder5valueEv(__this) }
    }
}

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "12ParamIntView"]
#[repr(C, align(8))]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=ParamIntView")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct ParamIntView<'a> {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
    /// Reason for representing this field as a blob of bytes:
    /// Types of non-public C++ fields can be elided away
    pub(crate) value_: [::core::mem::MaybeUninit<u8>; 8],
    __marker_a: ::core::marker::PhantomData<fn(&'a ()) -> &'a ()>,
}
/// Cannot infer `Send` because:
/// * field `value_` is represented as opaque bytes
impl<'a> !Send for ParamIntView<'a> {}
/// Cannot infer `Sync` because:
/// * field `value_` is represented as opaque bytes
impl<'a> !Sync for ParamIntView<'a> {}
unsafe impl<'a> ::cxx::ExternType for ParamIntView<'a> {
    type Id = ::cxx::type_id!("ParamIntView");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("ParamIntView"), crate::ParamIntView<'_>);
impl<'a> ParamIntView<'a> {
    #[inline(always)]
    pub fn Get<'__this>(&'__this self) -> ::ffi_11::c_int {
        unsafe { self::param_int_view::Get(self) }
    }
}

impl<'a> From<&'a ::ffi_11::c_int> for ParamIntView<'a> {
    #[inline(always)]
    fn from(args: &'a ::ffi_11::c_int) -> Self {
        let mut value = args;
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN12ParamIntViewC1ERKi(&raw mut tmp as *mut _, value);
            tmp.assume_init()
        }
    }
}
impl<'a> ::ctor::CtorNew<&'a ::ffi_11::c_int> for ParamIntView<'a> {
    type CtorType = Self;
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: &'a ::ffi_11::c_int) -> Self::CtorType {
        <Self as From<&'a ::ffi_11::c_int>>::from(args)
    }
}

pub mod param_int_view {
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn Get<'__this, 'a>(__this: &'__this crate::ParamIntView<'a>) -> ::ffi_11::c_int {
        unsafe { crate::detail::__rust_thunk___ZNK12ParamIntView3GetEv(__this) }
    }
}

forward_declare::forward_declare!(pub IncompleteTarget = forward_declare::symbol!("IncompleteTarget"));

#[cfi_encoding = "15ThreadSafeStore"]
#[repr(C, align(4))]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=ThreadSafeStore")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_thread_safe=")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct ThreadSafeStore {
    __opaque: ::core::cell::UnsafeCell<[::core::mem::MaybeUninit<u8>; 4]>,
}
unsafe impl Send for ThreadSafeStore {}
unsafe impl Sync for ThreadSafeStore {}
unsafe impl ::cxx::ExternType for ThreadSafeStore {
    type Id = ::cxx::type_id!("ThreadSafeStore");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("ThreadSafeStore"),
    crate::ThreadSafeStore
);
impl ThreadSafeStore {
    #[inline(always)]
    pub fn GetValue<'__this>(&'__this self) -> ::ffi_11::c_int {
        unsafe { self::thread_safe_store::GetValue(self) }
    }
    #[inline(always)]
    pub fn AddAndGet<'__this>(&'__this self, delta: ::ffi_11::c_int) -> ::ffi_11::c_int {
        unsafe { self::thread_safe_store::AddAndGet(self, delta) }
    }
}

impl Clone for ThreadSafeStore {
    #[inline(always)]
    fn clone<'__param_0>(&'__param_0 self) -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN15ThreadSafeStoreC1ERKS_(&raw mut tmp as *mut _, self);
            tmp.assume_init()
        }
    }
    fn clone_from(&mut self, other: &Self) {
        use ::ctor::UnpinAssign;
        self.unpin_assign(other);
    }
}

impl From<::ctor::RvalueReference<'_, Self>> for ThreadSafeStore {
    #[inline(always)]
    fn from(args: ::ctor::RvalueReference<'_, Self>) -> Self {
        let mut __param_0 = args;
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN15ThreadSafeStoreC1EOS_(
                &raw mut tmp as *mut _,
                __param_0,
            );
            tmp.assume_init()
        }
    }
}
impl ::ctor::CtorNew<::ctor::RvalueReference<'_, Self>> for ThreadSafeStore {
    type CtorType = Self;
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: ::ctor::RvalueReference<'_, Self>) -> Self::CtorType {
        <Self as From<::ctor::RvalueReference<'_, Self>>>::from(args)
    }
}

impl<'__param_0> ::ctor::UnpinAssign<&'__param_0 Self> for ThreadSafeStore {
    #[inline(always)]
    fn unpin_assign<'__this>(&'__this mut self, __param_0: &'__param_0 Self) {
        unsafe {
            crate::detail::__rust_thunk___ZN15ThreadSafeStoreaSERKS_(self, __param_0);
        }
    }
}

impl ::ctor::UnpinAssign<::ctor::RvalueReference<'_, Self>> for ThreadSafeStore {
    #[inline(always)]
    fn unpin_assign<'__this>(&'__this mut self, __param_0: ::ctor::RvalueReference<'_, Self>) {
        unsafe {
            crate::detail::__rust_thunk___ZN15ThreadSafeStoreaSEOS_(self, __param_0);
        }
    }
}

impl From<::ffi_11::c_int> for ThreadSafeStore {
    #[inline(always)]
    fn from(args: ::ffi_11::c_int) -> Self {
        let mut value = args;
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN15ThreadSafeStoreC1Ei(&raw mut tmp as *mut _, value);
            tmp.assume_init()
        }
    }
}
impl ::ctor::CtorNew<::ffi_11::c_int> for ThreadSafeStore {
    type CtorType = Self;
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: ::ffi_11::c_int) -> Self::CtorType {
        <Self as From<::ffi_11::c_int>>::from(args)
    }
}

pub mod thread_safe_store {
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn GetValue<'__this>(__this: &'__this crate::ThreadSafeStore) -> ::ffi_11::c_int {
        unsafe { crate::detail::__rust_thunk___ZNK15ThreadSafeStore8GetValueEv(__this) }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn AddAndGet<'__this>(
        __this: &'__this crate::ThreadSafeStore,
        delta: ::ffi_11::c_int,
    ) -> ::ffi_11::c_int {
        unsafe { crate::detail::__rust_thunk___ZN15ThreadSafeStore9AddAndGetEi(__this, delta) }
    }
}

/// References in absl::FunctionRef (Unpin, !Unpin, const, non-const).
///
/// # Safety
///
/// The caller must ensure that the following unsafe arguments are not misused by the function:
/// * `f`: Callable takes unsafe parameters: param 1 is of unsafe type raw pointer
#[inline(always)]
pub unsafe fn MutateUnpinWithFunctionRef(
    initial: ::ffi_11::c_int,
    f: &(dyn ::core::ops::Fn(*mut crate::UnpinBox) + ::core::marker::Sync + '_),
) -> ::ffi_11::c_int {
    unsafe {
        crate::detail::__rust_thunk___Z26MutateUnpinWithFunctionRefiN4absl11FunctionRefIFvR8UnpinBoxEEE(initial,::crubit_support::bridge::unstable_encode!(@::crubit_support::bridge::FunctionRefAbi::<'_,dyn::core::ops::Fn(*mut crate::UnpinBox)+::core::marker::Sync+'_>::new(),::crubit_support::bridge::FunctionRefAbi<'static,dyn::core::ops::Fn(*mut crate::UnpinBox)+::core::marker::Sync+'static>,f).as_ptr()as*const u8)
    }
}

/// # Safety
///
/// The caller must ensure that the following unsafe arguments are not misused by the function:
/// * `f`: Callable takes unsafe parameters: param 1 is of unsafe type raw pointer
#[inline(always)]
pub unsafe fn ReadUnpinWithFunctionRef(
    value: ::ffi_11::c_int,
    f: &(dyn ::core::ops::Fn(*const crate::UnpinBox) -> ::ffi_11::c_int
          + ::core::marker::Sync
          + '_),
) -> ::ffi_11::c_int {
    unsafe {
        crate::detail::__rust_thunk___Z24ReadUnpinWithFunctionRefiN4absl11FunctionRefIFiRK8UnpinBoxEEE(value,::crubit_support::bridge::unstable_encode!(@::crubit_support::bridge::FunctionRefAbi::<'_,dyn::core::ops::Fn(*const crate::UnpinBox)->::ffi_11::c_int+::core::marker::Sync+'_>::new(),::crubit_support::bridge::FunctionRefAbi<'static,dyn::core::ops::Fn(*const crate::UnpinBox)->::ffi_11::c_int+::core::marker::Sync+'static>,f).as_ptr()as*const u8)
    }
}

/// # Safety
///
/// The caller must ensure that the following unsafe arguments are not misused by the function:
/// * `f`: Callable takes unsafe parameters: param 1 is of unsafe type raw pointer
#[inline(always)]
pub unsafe fn BuildNonUnpinWithFunctionRef(
    initial: ::ffi_11::c_int,
    f: &(dyn ::core::ops::Fn(*mut crate::NonUnpinBuilder) + ::core::marker::Sync + '_),
) -> ::ffi_11::c_int {
    unsafe {
        crate::detail::__rust_thunk___Z28BuildNonUnpinWithFunctionRefiN4absl11FunctionRefIFvR15NonUnpinBuilderEEE(initial,::crubit_support::bridge::unstable_encode!(@::crubit_support::bridge::FunctionRefAbi::<'_,dyn::core::ops::Fn(*mut crate::NonUnpinBuilder)+::core::marker::Sync+'_>::new(),::crubit_support::bridge::FunctionRefAbi<'static,dyn::core::ops::Fn(*mut crate::NonUnpinBuilder)+::core::marker::Sync+'static>,f).as_ptr()as*const u8)
    }
}

/// # Safety
///
/// The caller must ensure that the following unsafe arguments are not misused by the function:
/// * `f`: Callable takes unsafe parameters: param 1 is of unsafe type raw pointer
#[inline(always)]
pub unsafe fn ReadNonUnpinWithFunctionRef(
    value: ::ffi_11::c_int,
    f: &(dyn ::core::ops::Fn(*const crate::NonUnpinBuilder) -> ::ffi_11::c_int
          + ::core::marker::Sync
          + '_),
) -> ::ffi_11::c_int {
    unsafe {
        crate::detail::__rust_thunk___Z27ReadNonUnpinWithFunctionRefiN4absl11FunctionRefIFiRK15NonUnpinBuilderEEE(value,::crubit_support::bridge::unstable_encode!(@::crubit_support::bridge::FunctionRefAbi::<'_,dyn::core::ops::Fn(*const crate::NonUnpinBuilder)->::ffi_11::c_int+::core::marker::Sync+'_>::new(),::crubit_support::bridge::FunctionRefAbi<'static,dyn::core::ops::Fn(*const crate::NonUnpinBuilder)->::ffi_11::c_int+::core::marker::Sync+'static>,f).as_ptr()as*const u8)
    }
}

/// References in absl::AnyInvocable.
///
/// # Safety
///
/// The caller must ensure that the following unsafe arguments are not misused by the function:
/// * `f`: Callable takes unsafe parameters: param 1 is of unsafe type raw pointer
#[inline(always)]
pub unsafe fn MutateUnpinWithAnyInvocable(
    initial: ::ffi_11::c_int,
    f: ::alloc::boxed::Box<
        dyn ::core::ops::Fn(*mut crate::UnpinBox)
            + ::core::marker::Send
            + ::core::marker::Sync
            + 'static,
    >,
) -> ::ffi_11::c_int {
    unsafe {
        crate::detail::__rust_thunk___Z27MutateUnpinWithAnyInvocableiN4absl12AnyInvocableIKFvR8UnpinBoxEEE(initial,::crubit_support::bridge::unstable_encode!(@::any_invocable::AnyInvocableAbi::<dyn::core::ops::Fn(*mut crate::UnpinBox)+::core::marker::Send+::core::marker::Sync+'static>::new(::alloc::boxed::Box::new(|_: *mut crate::UnpinBox|{ ::core::panic!("moved-from value") }),|raw_any_invocable: ::cc_std::std::unique_ptr<::any_invocable::RawAnyInvocable>|->::alloc::boxed::Box<dyn::core::ops::Fn(*mut crate::UnpinBox)+::core::marker::Send+::core::marker::Sync+'static>{ ::alloc::boxed::Box::new(move|param_0: *mut crate::UnpinBox|{ unsafe{ crate::detail::__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFvR8UnpinBoxEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(::cc_std::std::unique_ptr::as_ptr(&raw_any_invocable)as*mut _,param_0) }; }) },),::any_invocable::AnyInvocableAbi<dyn::core::ops::Fn(*mut crate::UnpinBox)+::core::marker::Send+::core::marker::Sync+'static>,f).as_ptr()as*const u8)
    }
}

/// # Safety
///
/// The caller must ensure that the following unsafe arguments are not misused by the function:
/// * `f`: Callable takes unsafe parameters: param 1 is of unsafe type raw pointer
#[inline(always)]
pub unsafe fn ReadUnpinWithAnyInvocable(
    value: ::ffi_11::c_int,
    f: ::alloc::boxed::Box<
        dyn ::core::ops::Fn(*const crate::UnpinBox) -> ::ffi_11::c_int
            + ::core::marker::Send
            + ::core::marker::Sync
            + 'static,
    >,
) -> ::ffi_11::c_int {
    unsafe {
        crate::detail::__rust_thunk___Z25ReadUnpinWithAnyInvocableiN4absl12AnyInvocableIKFiRK8UnpinBoxEEE(value,::crubit_support::bridge::unstable_encode!(@::any_invocable::AnyInvocableAbi::<dyn::core::ops::Fn(*const crate::UnpinBox)->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>::new(::alloc::boxed::Box::new(|_: *const crate::UnpinBox|->::ffi_11::c_int{ ::core::panic!("moved-from value") }),|raw_any_invocable: ::cc_std::std::unique_ptr<::any_invocable::RawAnyInvocable>|->::alloc::boxed::Box<dyn::core::ops::Fn(*const crate::UnpinBox)->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>{ ::alloc::boxed::Box::new(move|param_0: *const crate::UnpinBox|->::ffi_11::c_int{ unsafe{ crate::detail::__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFiRK8UnpinBoxEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(::cc_std::std::unique_ptr::as_ptr(&raw_any_invocable)as*mut _,param_0) } }) },),::any_invocable::AnyInvocableAbi<dyn::core::ops::Fn(*const crate::UnpinBox)->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>,f).as_ptr()as*const u8)
    }
}

/// # Safety
///
/// The caller must ensure that the following unsafe arguments are not misused by the function:
/// * `f`: Callable takes unsafe parameters: param 1 is of unsafe type raw pointer
#[inline(always)]
pub unsafe fn BuildNonUnpinWithAnyInvocable(
    initial: ::ffi_11::c_int,
    f: ::alloc::boxed::Box<
        dyn ::core::ops::Fn(*mut crate::NonUnpinBuilder)
            + ::core::marker::Send
            + ::core::marker::Sync
            + 'static,
    >,
) -> ::ffi_11::c_int {
    unsafe {
        crate::detail::__rust_thunk___Z29BuildNonUnpinWithAnyInvocableiN4absl12AnyInvocableIKFvR15NonUnpinBuilderEEE(initial,::crubit_support::bridge::unstable_encode!(@::any_invocable::AnyInvocableAbi::<dyn::core::ops::Fn(*mut crate::NonUnpinBuilder)+::core::marker::Send+::core::marker::Sync+'static>::new(::alloc::boxed::Box::new(|_: *mut crate::NonUnpinBuilder|{ ::core::panic!("moved-from value") }),|raw_any_invocable: ::cc_std::std::unique_ptr<::any_invocable::RawAnyInvocable>|->::alloc::boxed::Box<dyn::core::ops::Fn(*mut crate::NonUnpinBuilder)+::core::marker::Send+::core::marker::Sync+'static>{ ::alloc::boxed::Box::new(move|param_0: *mut crate::NonUnpinBuilder|{ unsafe{ crate::detail::__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFvR15NonUnpinBuilderEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(::cc_std::std::unique_ptr::as_ptr(&raw_any_invocable)as*mut _,param_0) }; }) },),::any_invocable::AnyInvocableAbi<dyn::core::ops::Fn(*mut crate::NonUnpinBuilder)+::core::marker::Send+::core::marker::Sync+'static>,f).as_ptr()as*const u8)
    }
}

/// absl::string_view and std::string_view in callables.
#[inline(always)]
pub fn WithAbslStringViewFunctionRef(
    f: &(dyn ::core::ops::Fn(::cc_std::std::__u::raw_string_view) -> ::ffi_11::c_int
          + ::core::marker::Sync
          + '_),
) -> ::ffi_11::c_int {
    unsafe {
        crate::detail::__rust_thunk___Z29WithAbslStringViewFunctionRefN4absl11FunctionRefIFiNSt3__u17basic_string_viewIcNS1_11char_traitsIcEEEEEEE(::crubit_support::bridge::unstable_encode!(@::crubit_support::bridge::FunctionRefAbi::<'_,dyn::core::ops::Fn(::cc_std::std::__u::raw_string_view)->::ffi_11::c_int+::core::marker::Sync+'_>::new(),::crubit_support::bridge::FunctionRefAbi<'static,dyn::core::ops::Fn(::cc_std::std::__u::raw_string_view)->::ffi_11::c_int+::core::marker::Sync+'static>,f).as_ptr()as*const u8)
    }
}

#[inline(always)]
pub fn WithAbslStringViewAnyInvocable(
    f: ::alloc::boxed::Box<
        dyn ::core::ops::Fn(::cc_std::std::__u::raw_string_view) -> ::ffi_11::c_int
            + ::core::marker::Send
            + ::core::marker::Sync
            + 'static,
    >,
) -> ::ffi_11::c_int {
    unsafe {
        crate::detail::__rust_thunk___Z30WithAbslStringViewAnyInvocableN4absl12AnyInvocableIKFiNSt3__u17basic_string_viewIcNS1_11char_traitsIcEEEEEEE(::crubit_support::bridge::unstable_encode!(@::any_invocable::AnyInvocableAbi::<dyn::core::ops::Fn(::cc_std::std::__u::raw_string_view)->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>::new(::alloc::boxed::Box::new(|_: ::cc_std::std::__u::raw_string_view|->::ffi_11::c_int{ ::core::panic!("moved-from value") }),|raw_any_invocable: ::cc_std::std::unique_ptr<::any_invocable::RawAnyInvocable>|->::alloc::boxed::Box<dyn::core::ops::Fn(::cc_std::std::__u::raw_string_view)->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>{ ::alloc::boxed::Box::new(move|param_0: ::cc_std::std::__u::raw_string_view|->::ffi_11::c_int{ unsafe{ crate::detail::__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFiNSt3__u17basic_string_viewIcNS1_11char_traitsIcEEEEEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(::cc_std::std::unique_ptr::as_ptr(&raw_any_invocable)as*mut _,::core::mem::MaybeUninit::new(param_0).as_mut_ptr()) } }) },),::any_invocable::AnyInvocableAbi<dyn::core::ops::Fn(::cc_std::std::__u::raw_string_view)->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>,f).as_ptr()as*const u8)
    }
}

#[inline(always)]
pub fn WithStdStringViewAnyInvocable(
    f: ::alloc::boxed::Box<
        dyn ::core::ops::Fn(::cc_std::std::__u::raw_string_view) -> ::ffi_11::c_int
            + ::core::marker::Send
            + ::core::marker::Sync
            + 'static,
    >,
) -> ::ffi_11::c_int {
    unsafe {
        crate::detail::__rust_thunk___Z29WithStdStringViewAnyInvocableN4absl12AnyInvocableIKFiNSt3__u17basic_string_viewIcNS1_11char_traitsIcEEEEEEE(::crubit_support::bridge::unstable_encode!(@::any_invocable::AnyInvocableAbi::<dyn::core::ops::Fn(::cc_std::std::__u::raw_string_view)->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>::new(::alloc::boxed::Box::new(|_: ::cc_std::std::__u::raw_string_view|->::ffi_11::c_int{ ::core::panic!("moved-from value") }),|raw_any_invocable: ::cc_std::std::unique_ptr<::any_invocable::RawAnyInvocable>|->::alloc::boxed::Box<dyn::core::ops::Fn(::cc_std::std::__u::raw_string_view)->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>{ ::alloc::boxed::Box::new(move|param_0: ::cc_std::std::__u::raw_string_view|->::ffi_11::c_int{ unsafe{ crate::detail::__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFiNSt3__u17basic_string_viewIcNS1_11char_traitsIcEEEEEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(::cc_std::std::unique_ptr::as_ptr(&raw_any_invocable)as*mut _,::core::mem::MaybeUninit::new(param_0).as_mut_ptr()) } }) },),::any_invocable::AnyInvocableAbi<dyn::core::ops::Fn(::cc_std::std::__u::raw_string_view)->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>,f).as_ptr()as*const u8)
    }
}

/// absl::Span in callables.
///
/// # Safety
///
/// The caller must ensure that the following unsafe arguments are not misused by the function:
/// * `f`: Callable takes unsafe parameters: param 1 is of unsafe type type __CcTemplateInstN4absl4SpanIKiEE has 1 lifetime parameter, but 0 were provided; callers must ensure that arguments have the appropriate lifetime
#[inline(always)]
pub unsafe fn WithSpanFunctionRef(
    f: &(dyn ::core::ops::Fn(
        ::_y__y_third_party_y_absl_y_types_x_span::absl::Span<'_, ::ffi_11::c_int>,
    ) -> ::ffi_11::c_int
          + ::core::marker::Sync
          + '_),
) -> ::ffi_11::c_int {
    unsafe {
        crate::detail::__rust_thunk___Z19WithSpanFunctionRefN4absl11FunctionRefIFiNS_4SpanIKiEEEEE(::crubit_support::bridge::unstable_encode!(@::crubit_support::bridge::FunctionRefAbi::<'_,dyn::core::ops::Fn(::_y__y_third_party_y_absl_y_types_x_span::absl::Span<'_,::ffi_11::c_int>)->::ffi_11::c_int+::core::marker::Sync+'_>::new(),::crubit_support::bridge::FunctionRefAbi<'static,dyn::core::ops::Fn(::_y__y_third_party_y_absl_y_types_x_span::absl::Span<'_,::ffi_11::c_int>)->::ffi_11::c_int+::core::marker::Sync+'static>,f).as_ptr()as*const u8)
    }
}

/// Lifetime-parameterized record in callables (by value, by ref, in optional).
///
/// # Safety
///
/// The caller must ensure that the following unsafe arguments are not misused by the function:
/// * `f`: Callable takes unsafe parameters: param 1 is of unsafe type type ParamIntView has 1 lifetime parameter, but 0 were provided; callers must ensure that arguments have the appropriate lifetime
#[inline(always)]
pub unsafe fn WithViewFunctionRef(
    value: ::ffi_11::c_int,
    f: &(dyn ::core::ops::Fn(crate::ParamIntView<'static>) -> ::ffi_11::c_int
          + ::core::marker::Sync
          + '_),
) -> ::ffi_11::c_int {
    unsafe {
        crate::detail::__rust_thunk___Z19WithViewFunctionRefiN4absl11FunctionRefIFi12ParamIntViewEEE(value,::crubit_support::bridge::unstable_encode!(@::crubit_support::bridge::FunctionRefAbi::<'_,dyn::core::ops::Fn(crate::ParamIntView<'static>)->::ffi_11::c_int+::core::marker::Sync+'_>::new(),::crubit_support::bridge::FunctionRefAbi<'static,dyn::core::ops::Fn(crate::ParamIntView<'static>)->::ffi_11::c_int+::core::marker::Sync+'static>,f).as_ptr()as*const u8)
    }
}

/// # Safety
///
/// The caller must ensure that the following unsafe arguments are not misused by the function:
/// * `f`: Callable takes unsafe parameters: param 1 is of unsafe type type ParamIntView has 1 lifetime parameter, but 0 were provided; callers must ensure that arguments have the appropriate lifetime
#[inline(always)]
pub unsafe fn WithViewAnyInvocable(
    value: ::ffi_11::c_int,
    f: ::alloc::boxed::Box<
        dyn ::core::ops::Fn(crate::ParamIntView<'static>) -> ::ffi_11::c_int
            + ::core::marker::Send
            + ::core::marker::Sync
            + 'static,
    >,
) -> ::ffi_11::c_int {
    unsafe {
        crate::detail::__rust_thunk___Z20WithViewAnyInvocableiN4absl12AnyInvocableIKFi12ParamIntViewEEE(value,::crubit_support::bridge::unstable_encode!(@::any_invocable::AnyInvocableAbi::<dyn::core::ops::Fn(crate::ParamIntView<'static>)->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>::new(::alloc::boxed::Box::new(|_: crate::ParamIntView<'static>|->::ffi_11::c_int{ ::core::panic!("moved-from value") }),|raw_any_invocable: ::cc_std::std::unique_ptr<::any_invocable::RawAnyInvocable>|->::alloc::boxed::Box<dyn::core::ops::Fn(crate::ParamIntView<'static>)->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>{ ::alloc::boxed::Box::new(move|param_0: crate::ParamIntView<'static>|->::ffi_11::c_int{ unsafe{ crate::detail::__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFi12ParamIntViewEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(::cc_std::std::unique_ptr::as_ptr(&raw_any_invocable)as*mut _,::core::mem::MaybeUninit::new(param_0).as_mut_ptr()) } }) },),::any_invocable::AnyInvocableAbi<dyn::core::ops::Fn(crate::ParamIntView<'static>)->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>,f).as_ptr()as*const u8)
    }
}

/// # Safety
///
/// The caller must ensure that the following unsafe arguments are not misused by the function:
/// * `f`: Callable takes unsafe parameters: param 1 is of unsafe type raw pointer
#[inline(always)]
pub unsafe fn WithConstViewRefFunctionRef(
    value: ::ffi_11::c_int,
    f: &(dyn ::core::ops::Fn(*const crate::ParamIntView<'static>) -> ::ffi_11::c_int
          + ::core::marker::Sync
          + '_),
) -> ::ffi_11::c_int {
    unsafe {
        crate::detail::__rust_thunk___Z27WithConstViewRefFunctionRefiN4absl11FunctionRefIFiRK12ParamIntViewEEE(value,::crubit_support::bridge::unstable_encode!(@::crubit_support::bridge::FunctionRefAbi::<'_,dyn::core::ops::Fn(*const crate::ParamIntView<'static>)->::ffi_11::c_int+::core::marker::Sync+'_>::new(),::crubit_support::bridge::FunctionRefAbi<'static,dyn::core::ops::Fn(*const crate::ParamIntView<'static>)->::ffi_11::c_int+::core::marker::Sync+'static>,f).as_ptr()as*const u8)
    }
}

#[inline(always)]
pub fn WithOptionalViewAnyInvocable(
    value: ::ffi_11::c_int,
    f: ::alloc::boxed::Box<
        dyn ::core::ops::Fn(
                ::cc_std::std::trivial_optional<crate::ParamIntView<'static>>,
            ) -> ::ffi_11::c_int
            + ::core::marker::Send
            + ::core::marker::Sync
            + 'static,
    >,
) -> ::ffi_11::c_int {
    unsafe {
        crate::detail::__rust_thunk___Z28WithOptionalViewAnyInvocableiN4absl12AnyInvocableIKFiNSt3__u8optionalI12ParamIntViewEEEEE(value,::crubit_support::bridge::unstable_encode!(@::any_invocable::AnyInvocableAbi::<dyn::core::ops::Fn(::cc_std::std::trivial_optional::<crate::ParamIntView<'static>>)->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>::new(::alloc::boxed::Box::new(|_: ::cc_std::std::trivial_optional::<crate::ParamIntView<'static>>|->::ffi_11::c_int{ ::core::panic!("moved-from value") }),|raw_any_invocable: ::cc_std::std::unique_ptr<::any_invocable::RawAnyInvocable>|->::alloc::boxed::Box<dyn::core::ops::Fn(::cc_std::std::trivial_optional::<crate::ParamIntView<'static>>)->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>{ ::alloc::boxed::Box::new(move|param_0: ::cc_std::std::trivial_optional::<crate::ParamIntView<'static>>|->::ffi_11::c_int{ unsafe{ crate::detail::__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFiNSt3__u8optionalI12ParamIntViewEEEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(::cc_std::std::unique_ptr::as_ptr(&raw_any_invocable)as*mut _,::core::mem::MaybeUninit::new(param_0).as_mut_ptr()) } }) },),::any_invocable::AnyInvocableAbi<dyn::core::ops::Fn(::cc_std::std::trivial_optional::<crate::ParamIntView<'static>>)->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>,f).as_ptr()as*const u8)
    }
}

/// Incomplete type reference in callables (binds as CRef / CMut).
///
/// # Safety
///
/// The caller must ensure that the following unsafe arguments are not misused by the function:
/// * `f`: Callable takes unsafe parameters: param 1 is of unsafe type raw pointer
#[inline(always)]
pub unsafe fn WithIncompleteRefFunctionRef(
    f: &(dyn ::core::ops::Fn(*const crate::IncompleteTarget) + ::core::marker::Sync + '_),
) {
    unsafe {
        crate::detail::__rust_thunk___Z28WithIncompleteRefFunctionRefN4absl11FunctionRefIFvRK16IncompleteTargetEEE(::crubit_support::bridge::unstable_encode!(@::crubit_support::bridge::FunctionRefAbi::<'_,dyn::core::ops::Fn(*const crate::IncompleteTarget)+::core::marker::Sync+'_>::new(),::crubit_support::bridge::FunctionRefAbi<'static,dyn::core::ops::Fn(*const crate::IncompleteTarget)+::core::marker::Sync+'static>,f).as_ptr()as*const u8)
    }
}

/// CRUBIT_THREAD_SAFE references in callables (bind as `&ThreadSafeStore`).
///
/// # Safety
///
/// The caller must ensure that the following unsafe arguments are not misused by the function:
/// * `f`: Callable takes unsafe parameters: param 1 is of unsafe type raw pointer
#[inline(always)]
pub unsafe fn WithThreadSafeMutRefFunctionRef(
    initial: ::ffi_11::c_int,
    f: &(dyn ::core::ops::Fn(*mut crate::ThreadSafeStore) -> ::ffi_11::c_int
          + ::core::marker::Sync
          + '_),
) -> ::ffi_11::c_int {
    unsafe {
        crate::detail::__rust_thunk___Z31WithThreadSafeMutRefFunctionRefiN4absl11FunctionRefIFiR15ThreadSafeStoreEEE(initial,::crubit_support::bridge::unstable_encode!(@::crubit_support::bridge::FunctionRefAbi::<'_,dyn::core::ops::Fn(*mut crate::ThreadSafeStore)->::ffi_11::c_int+::core::marker::Sync+'_>::new(),::crubit_support::bridge::FunctionRefAbi<'static,dyn::core::ops::Fn(*mut crate::ThreadSafeStore)->::ffi_11::c_int+::core::marker::Sync+'static>,f).as_ptr()as*const u8)
    }
}

/// # Safety
///
/// The caller must ensure that the following unsafe arguments are not misused by the function:
/// * `f`: Callable takes unsafe parameters: param 1 is of unsafe type raw pointer
#[inline(always)]
pub unsafe fn WithThreadSafeConstRefFunctionRef(
    initial: ::ffi_11::c_int,
    f: &(dyn ::core::ops::Fn(*const crate::ThreadSafeStore) -> ::ffi_11::c_int
          + ::core::marker::Sync
          + '_),
) -> ::ffi_11::c_int {
    unsafe {
        crate::detail::__rust_thunk___Z33WithThreadSafeConstRefFunctionRefiN4absl11FunctionRefIFiRK15ThreadSafeStoreEEE(initial,::crubit_support::bridge::unstable_encode!(@::crubit_support::bridge::FunctionRefAbi::<'_,dyn::core::ops::Fn(*const crate::ThreadSafeStore)->::ffi_11::c_int+::core::marker::Sync+'_>::new(),::crubit_support::bridge::FunctionRefAbi<'static,dyn::core::ops::Fn(*const crate::ThreadSafeStore)->::ffi_11::c_int+::core::marker::Sync+'static>,f).as_ptr()as*const u8)
    }
}

/// Returned callables with reference / view / string_view parameters.
#[inline(always)]
pub fn MakeUnpinReader() -> ::alloc::boxed::Box<
    dyn ::core::ops::Fn(*const crate::UnpinBox) -> ::ffi_11::c_int
        + ::core::marker::Send
        + ::core::marker::Sync
        + 'static,
> {
    unsafe {
        ::crubit_support::bridge::unstable_return!(@::any_invocable::AnyInvocableAbi::<dyn::core::ops::Fn(*const crate::UnpinBox)->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>::new(::alloc::boxed::Box::new(|_: *const crate::UnpinBox|->::ffi_11::c_int{ ::core::panic!("moved-from value") }),|raw_any_invocable: ::cc_std::std::unique_ptr<::any_invocable::RawAnyInvocable>|->::alloc::boxed::Box<dyn::core::ops::Fn(*const crate::UnpinBox)->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>{ ::alloc::boxed::Box::new(move|param_0: *const crate::UnpinBox|->::ffi_11::c_int{ unsafe{ crate::detail::__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFiRK8UnpinBoxEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(::cc_std::std::unique_ptr::as_ptr(&raw_any_invocable)as*mut _,param_0) } }) },),::any_invocable::AnyInvocableAbi<dyn::core::ops::Fn(*const crate::UnpinBox)->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>,|__crubit_return_abi_buffer|{ crate::detail::__rust_thunk___Z15MakeUnpinReaderv(__crubit_return_abi_buffer,); })
    }
}

#[inline(always)]
pub fn MakeStringViewLengthReader() -> ::alloc::boxed::Box<
    dyn ::core::ops::Fn(::cc_std::std::__u::raw_string_view) -> ::ffi_11::c_int
        + ::core::marker::Send
        + ::core::marker::Sync
        + 'static,
> {
    unsafe {
        ::crubit_support::bridge::unstable_return!(@::any_invocable::AnyInvocableAbi::<dyn::core::ops::Fn(::cc_std::std::__u::raw_string_view)->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>::new(::alloc::boxed::Box::new(|_: ::cc_std::std::__u::raw_string_view|->::ffi_11::c_int{ ::core::panic!("moved-from value") }),|raw_any_invocable: ::cc_std::std::unique_ptr<::any_invocable::RawAnyInvocable>|->::alloc::boxed::Box<dyn::core::ops::Fn(::cc_std::std::__u::raw_string_view)->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>{ ::alloc::boxed::Box::new(move|param_0: ::cc_std::std::__u::raw_string_view|->::ffi_11::c_int{ unsafe{ crate::detail::__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFiNSt3__u17basic_string_viewIcNS1_11char_traitsIcEEEEEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(::cc_std::std::unique_ptr::as_ptr(&raw_any_invocable)as*mut _,::core::mem::MaybeUninit::new(param_0).as_mut_ptr()) } }) },),::any_invocable::AnyInvocableAbi<dyn::core::ops::Fn(::cc_std::std::__u::raw_string_view)->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>,|__crubit_return_abi_buffer|{ crate::detail::__rust_thunk___Z26MakeStringViewLengthReaderv(__crubit_return_abi_buffer,); })
    }
}

#[inline(always)]
pub fn MakeParamIntViewReader() -> ::alloc::boxed::Box<
    dyn ::core::ops::Fn(crate::ParamIntView<'static>) -> ::ffi_11::c_int
        + ::core::marker::Send
        + ::core::marker::Sync
        + 'static,
> {
    unsafe {
        ::crubit_support::bridge::unstable_return!(@::any_invocable::AnyInvocableAbi::<dyn::core::ops::Fn(crate::ParamIntView<'static>)->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>::new(::alloc::boxed::Box::new(|_: crate::ParamIntView<'static>|->::ffi_11::c_int{ ::core::panic!("moved-from value") }),|raw_any_invocable: ::cc_std::std::unique_ptr<::any_invocable::RawAnyInvocable>|->::alloc::boxed::Box<dyn::core::ops::Fn(crate::ParamIntView<'static>)->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>{ ::alloc::boxed::Box::new(move|param_0: crate::ParamIntView<'static>|->::ffi_11::c_int{ unsafe{ crate::detail::__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFi12ParamIntViewEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(::cc_std::std::unique_ptr::as_ptr(&raw_any_invocable)as*mut _,::core::mem::MaybeUninit::new(param_0).as_mut_ptr()) } }) },),::any_invocable::AnyInvocableAbi<dyn::core::ops::Fn(crate::ParamIntView<'static>)->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>,|__crubit_return_abi_buffer|{ crate::detail::__rust_thunk___Z22MakeParamIntViewReaderv(__crubit_return_abi_buffer,); })
    }
}

/// Constructor taking absl::FunctionRef with a reference parameter (tests
/// From/CtorNew with HRTB lifetimes).
#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "18CallbackConfigured"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=CallbackConfigured")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct CallbackConfigured {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
    pub value: ::ffi_11::c_int,
}
unsafe impl ::cxx::ExternType for CallbackConfigured {
    type Id = ::cxx::type_id!("CallbackConfigured");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("CallbackConfigured"),
    crate::CallbackConfigured
);

/// # Safety
///
/// The caller must ensure that the following unsafe arguments are not misused by the function:
/// * `f`: Callable takes unsafe parameters: param 1 is of unsafe type raw pointer
impl<'__unelided>
    ::ctor::UnsafeFrom<
        &'__unelided (dyn ::core::ops::Fn(*mut crate::UnpinBox)
                          + ::core::marker::Sync
                          + '__unelided),
    > for CallbackConfigured
{
    #[inline(always)]
    unsafe fn unsafe_from(
        args: &'__unelided (dyn ::core::ops::Fn(*mut crate::UnpinBox)
                          + ::core::marker::Sync
                          + '__unelided),
    ) -> Self {
        let mut f = args;
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN18CallbackConfiguredC1EN4absl11FunctionRefIFvR8UnpinBoxEEE(&raw mut tmp as*mut _,::crubit_support::bridge::unstable_encode!(@::crubit_support::bridge::FunctionRefAbi::<'__unelided,dyn::core::ops::Fn(*mut crate::UnpinBox)+::core::marker::Sync+'__unelided>::new(),::crubit_support::bridge::FunctionRefAbi<'static,dyn::core::ops::Fn(*mut crate::UnpinBox)+::core::marker::Sync+'static>,f).as_ptr()as*const u8);
            tmp.assume_init()
        }
    }
}
impl<'__unelided>
    ::ctor::UnsafeCtorNew<
        &'__unelided (dyn ::core::ops::Fn(*mut crate::UnpinBox)
                          + ::core::marker::Sync
                          + '__unelided),
    > for CallbackConfigured
{
    type CtorType = Self;
    type Error = ::ctor::Infallible;
    #[inline(always)]
    unsafe fn ctor_new(
        args: &'__unelided (dyn ::core::ops::Fn(*mut crate::UnpinBox)
                          + ::core::marker::Sync
                          + '__unelided),
    ) -> Self::CtorType {
        unsafe {
            <Self as ::ctor::UnsafeFrom<
                &'__unelided (dyn ::core::ops::Fn(*mut crate::UnpinBox)
                                  + ::core::marker::Sync
                                  + '__unelided),
            >>::unsafe_from(args)
        }
    }
}

/// Class template instantiations that aren't named by a C++ type alias.
pub mod zz_template_instantiations {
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
        #[must_use]
        #[inline(always)]
        pub fn base<'__this>(&'__this self) -> *const ::ffi_11::c_char {
            unsafe {
                crate::detail::__rust_thunk__d9a3250e__ZNKSt3__u16reverse_iteratorIPKcE4baseEv(self)
            }
        }
    }

    impl Default for __CcTemplateInstNSt3__u16reverse_iteratorIPKcEE {
        #[inline(always)]
        fn default() -> Self {
            let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
            unsafe {
                crate::detail::__rust_thunk__16bfd54f__ZNSt3__u16reverse_iteratorIPKcEC1Ev(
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
                crate::detail::__rust_thunk__3b456029__ZNSt3__u16reverse_iteratorIPKcEC1ES2_(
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
}
mod detail {
    #[allow(unused_imports)]
    use super::*;
    unsafe extern "C" {
        pub(crate) unsafe fn __rust_thunk___ZN8UnpinBoxC1Ev(__this: *mut ::core::ffi::c_void);
        pub(crate) unsafe fn __rust_thunk___ZN15NonUnpinBuilderC1Ei(
            __this: *mut ::core::ffi::c_void,
            value: ::ffi_11::c_int,
        );
        pub(crate) unsafe fn __rust_thunk___ZN15NonUnpinBuilder8SetValueEi<'__this>(
            __this: ::core::pin::Pin<&'__this mut crate::NonUnpinBuilder>,
            value: ::ffi_11::c_int,
        );
        pub(crate) unsafe fn __rust_thunk___ZNK15NonUnpinBuilder5valueEv<'__this>(
            __this: &'__this crate::NonUnpinBuilder,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___ZN12ParamIntViewC1ERKi<'a>(
            __this: *mut ::core::ffi::c_void,
            value: &'a ::ffi_11::c_int,
        );
        pub(crate) unsafe fn __rust_thunk___ZNK12ParamIntView3GetEv<'__this, 'a>(
            __this: &'__this crate::ParamIntView<'a>,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___ZN15ThreadSafeStoreC1ERKS_<'__param_0>(
            __this: *mut ::core::ffi::c_void,
            __param_0: &'__param_0 crate::ThreadSafeStore,
        );
        pub(crate) unsafe fn __rust_thunk___ZN15ThreadSafeStoreC1EOS_(
            __this: *mut ::core::ffi::c_void,
            __param_0: ::ctor::RvalueReference<'_, crate::ThreadSafeStore>,
        );
        pub(crate) unsafe fn __rust_thunk___ZN15ThreadSafeStoreaSERKS_<'__param_0, '__this>(
            __this: &'__this mut crate::ThreadSafeStore,
            __param_0: &'__param_0 crate::ThreadSafeStore,
        ) -> &'__this mut crate::ThreadSafeStore;
        pub(crate) unsafe fn __rust_thunk___ZN15ThreadSafeStoreaSEOS_<'__this>(
            __this: &'__this mut crate::ThreadSafeStore,
            __param_0: ::ctor::RvalueReference<'_, crate::ThreadSafeStore>,
        ) -> &'__this mut crate::ThreadSafeStore;
        pub(crate) unsafe fn __rust_thunk___ZN15ThreadSafeStoreC1Ei(
            __this: *mut ::core::ffi::c_void,
            value: ::ffi_11::c_int,
        );
        pub(crate) unsafe fn __rust_thunk___ZNK15ThreadSafeStore8GetValueEv<'__this>(
            __this: &'__this crate::ThreadSafeStore,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___ZN15ThreadSafeStore9AddAndGetEi<'__this>(
            __this: &'__this crate::ThreadSafeStore,
            delta: ::ffi_11::c_int,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___Z26MutateUnpinWithFunctionRefiN4absl11FunctionRefIFvR8UnpinBoxEEE(
            initial: ::ffi_11::c_int,
            f: *const ::core::ffi::c_uchar,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___Z24ReadUnpinWithFunctionRefiN4absl11FunctionRefIFiRK8UnpinBoxEEE(
            value: ::ffi_11::c_int,
            f: *const ::core::ffi::c_uchar,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___Z28BuildNonUnpinWithFunctionRefiN4absl11FunctionRefIFvR15NonUnpinBuilderEEE(
            initial: ::ffi_11::c_int,
            f: *const ::core::ffi::c_uchar,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___Z27ReadNonUnpinWithFunctionRefiN4absl11FunctionRefIFiRK15NonUnpinBuilderEEE(
            value: ::ffi_11::c_int,
            f: *const ::core::ffi::c_uchar,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___Z27MutateUnpinWithAnyInvocableiN4absl12AnyInvocableIKFvR8UnpinBoxEEE(
            initial: ::ffi_11::c_int,
            f: *const ::core::ffi::c_uchar,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___Z25ReadUnpinWithAnyInvocableiN4absl12AnyInvocableIKFiRK8UnpinBoxEEE(
            value: ::ffi_11::c_int,
            f: *const ::core::ffi::c_uchar,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___Z29BuildNonUnpinWithAnyInvocableiN4absl12AnyInvocableIKFvR15NonUnpinBuilderEEE(
            initial: ::ffi_11::c_int,
            f: *const ::core::ffi::c_uchar,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___Z29WithAbslStringViewFunctionRefN4absl11FunctionRefIFiNSt3__u17basic_string_viewIcNS1_11char_traitsIcEEEEEEE(
            f: *const ::core::ffi::c_uchar,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___Z30WithAbslStringViewAnyInvocableN4absl12AnyInvocableIKFiNSt3__u17basic_string_viewIcNS1_11char_traitsIcEEEEEEE(
            f: *const ::core::ffi::c_uchar,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___Z29WithStdStringViewAnyInvocableN4absl12AnyInvocableIKFiNSt3__u17basic_string_viewIcNS1_11char_traitsIcEEEEEEE(
            f: *const ::core::ffi::c_uchar,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___Z19WithSpanFunctionRefN4absl11FunctionRefIFiNS_4SpanIKiEEEEE(
            f: *const ::core::ffi::c_uchar,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___Z19WithViewFunctionRefiN4absl11FunctionRefIFi12ParamIntViewEEE(
            value: ::ffi_11::c_int,
            f: *const ::core::ffi::c_uchar,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___Z20WithViewAnyInvocableiN4absl12AnyInvocableIKFi12ParamIntViewEEE(
            value: ::ffi_11::c_int,
            f: *const ::core::ffi::c_uchar,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___Z27WithConstViewRefFunctionRefiN4absl11FunctionRefIFiRK12ParamIntViewEEE(
            value: ::ffi_11::c_int,
            f: *const ::core::ffi::c_uchar,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___Z28WithOptionalViewAnyInvocableiN4absl12AnyInvocableIKFiNSt3__u8optionalI12ParamIntViewEEEEE(
            value: ::ffi_11::c_int,
            f: *const ::core::ffi::c_uchar,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___Z28WithIncompleteRefFunctionRefN4absl11FunctionRefIFvRK16IncompleteTargetEEE(
            f: *const ::core::ffi::c_uchar,
        );
        pub(crate) unsafe fn __rust_thunk___Z31WithThreadSafeMutRefFunctionRefiN4absl11FunctionRefIFiR15ThreadSafeStoreEEE(
            initial: ::ffi_11::c_int,
            f: *const ::core::ffi::c_uchar,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___Z33WithThreadSafeConstRefFunctionRefiN4absl11FunctionRefIFiRK15ThreadSafeStoreEEE(
            initial: ::ffi_11::c_int,
            f: *const ::core::ffi::c_uchar,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___Z15MakeUnpinReaderv(
            __return_abi_buffer: *mut ::core::ffi::c_uchar,
        );
        pub(crate) unsafe fn __rust_thunk___Z26MakeStringViewLengthReaderv(
            __return_abi_buffer: *mut ::core::ffi::c_uchar,
        );
        pub(crate) unsafe fn __rust_thunk___Z22MakeParamIntViewReaderv(
            __return_abi_buffer: *mut ::core::ffi::c_uchar,
        );
        pub(crate) unsafe fn __rust_thunk___ZN18CallbackConfiguredC1EN4absl11FunctionRefIFvR8UnpinBoxEEE<
            '__unelided,
        >(
            __this: *mut ::core::ffi::c_void,
            f: *const ::core::ffi::c_uchar,
        );
        pub(crate) unsafe fn __rust_thunk__16bfd54f__ZNSt3__u16reverse_iteratorIPKcEC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
        pub(crate) unsafe fn __rust_thunk__3b456029__ZNSt3__u16reverse_iteratorIPKcEC1ES2_(
            __this: *mut ::core::ffi::c_void,
            __x: *const ::ffi_11::c_char,
        );
        pub(crate) unsafe fn __rust_thunk__d9a3250e__ZNKSt3__u16reverse_iteratorIPKcE4baseEv<
            '__this,
        >(
            __this: &'__this crate::zz_template_instantiations::__CcTemplateInstNSt3__u16reverse_iteratorIPKcEE,
        ) -> *const ::ffi_11::c_char;
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKFi12ParamIntViewEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
        f: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn(crate::ParamIntView<'static>) -> ::ffi_11::c_int
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        >,
        param_0: *mut crate::ParamIntView<'static>,
    ) -> ::ffi_11::c_int {
        let param_0 = unsafe { ::core::ptr::read(param_0) };
        (unsafe { &*f })(param_0)
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_manager___CcTemplateInstN4absl12AnyInvocableIKFi12ParamIntViewEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
        operation: ::dyn_callable_rs::FunctionToCall,
        from: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn(crate::ParamIntView<'static>) -> ::ffi_11::c_int
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        >,
        to: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn(crate::ParamIntView<'static>) -> ::ffi_11::c_int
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
        pub(crate) unsafe fn __crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFi12ParamIntViewEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
            f: *mut ::any_invocable::RawAnyInvocable,
            param_0: *mut crate::ParamIntView<'static>,
        ) -> ::ffi_11::c_int;
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKFiNSt3__u17basic_string_viewIcNS1_11char_traitsIcEEEEEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
        f: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn(::cc_std::std::__u::raw_string_view) -> ::ffi_11::c_int
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        >,
        param_0: *mut ::cc_std::std::__u::raw_string_view,
    ) -> ::ffi_11::c_int {
        let param_0 = unsafe { ::core::ptr::read(param_0) };
        (unsafe { &*f })(param_0)
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_manager___CcTemplateInstN4absl12AnyInvocableIKFiNSt3__u17basic_string_viewIcNS1_11char_traitsIcEEEEEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
        operation: ::dyn_callable_rs::FunctionToCall,
        from: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn(::cc_std::std::__u::raw_string_view) -> ::ffi_11::c_int
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        >,
        to: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn(::cc_std::std::__u::raw_string_view) -> ::ffi_11::c_int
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
        pub(crate) unsafe fn __crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFiNSt3__u17basic_string_viewIcNS1_11char_traitsIcEEEEEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
            f: *mut ::any_invocable::RawAnyInvocable,
            param_0: *mut ::cc_std::std::__u::raw_string_view,
        ) -> ::ffi_11::c_int;
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKFiNSt3__u8optionalI12ParamIntViewEEEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
        f: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn(
                    ::cc_std::std::trivial_optional<crate::ParamIntView<'static>>,
                ) -> ::ffi_11::c_int
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        >,
        param_0: *mut ::cc_std::std::trivial_optional<crate::ParamIntView<'static>>,
    ) -> ::ffi_11::c_int {
        let param_0 = unsafe { ::core::ptr::read(param_0) };
        (unsafe { &*f })(param_0)
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_manager___CcTemplateInstN4absl12AnyInvocableIKFiNSt3__u8optionalI12ParamIntViewEEEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
        operation: ::dyn_callable_rs::FunctionToCall,
        from: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn(
                    ::cc_std::std::trivial_optional<crate::ParamIntView<'static>>,
                ) -> ::ffi_11::c_int
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        >,
        to: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn(
                    ::cc_std::std::trivial_optional<crate::ParamIntView<'static>>,
                ) -> ::ffi_11::c_int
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
        pub(crate) unsafe fn __crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFiNSt3__u8optionalI12ParamIntViewEEEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
            f: *mut ::any_invocable::RawAnyInvocable,
            param_0: *mut ::cc_std::std::trivial_optional<crate::ParamIntView<'static>>,
        ) -> ::ffi_11::c_int;
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKFiRK8UnpinBoxEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
        f: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn(*const crate::UnpinBox) -> ::ffi_11::c_int
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        >,
        param_0: *const crate::UnpinBox,
    ) -> ::ffi_11::c_int {
        (unsafe { &*f })(param_0)
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_manager___CcTemplateInstN4absl12AnyInvocableIKFiRK8UnpinBoxEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
        operation: ::dyn_callable_rs::FunctionToCall,
        from: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn(*const crate::UnpinBox) -> ::ffi_11::c_int
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        >,
        to: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn(*const crate::UnpinBox) -> ::ffi_11::c_int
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
        pub(crate) unsafe fn __crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFiRK8UnpinBoxEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
            f: *mut ::any_invocable::RawAnyInvocable,
            param_0: *const crate::UnpinBox,
        ) -> ::ffi_11::c_int;
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKFvR15NonUnpinBuilderEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
        f: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn(*mut crate::NonUnpinBuilder)
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        >,
        param_0: *mut crate::NonUnpinBuilder,
    ) {
        (unsafe { &*f })(param_0);
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_manager___CcTemplateInstN4absl12AnyInvocableIKFvR15NonUnpinBuilderEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
        operation: ::dyn_callable_rs::FunctionToCall,
        from: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn(*mut crate::NonUnpinBuilder)
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        >,
        to: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn(*mut crate::NonUnpinBuilder)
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
        pub(crate) unsafe fn __crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFvR15NonUnpinBuilderEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
            f: *mut ::any_invocable::RawAnyInvocable,
            param_0: *mut crate::NonUnpinBuilder,
        );
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKFvR8UnpinBoxEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
        f: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn(*mut crate::UnpinBox)
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        >,
        param_0: *mut crate::UnpinBox,
    ) {
        (unsafe { &*f })(param_0);
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_manager___CcTemplateInstN4absl12AnyInvocableIKFvR8UnpinBoxEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
        operation: ::dyn_callable_rs::FunctionToCall,
        from: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn(*mut crate::UnpinBox)
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        >,
        to: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn(*mut crate::UnpinBox)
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
        pub(crate) unsafe fn __crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFvR8UnpinBoxEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
            f: *mut ::any_invocable::RawAnyInvocable,
            param_0: *mut crate::UnpinBox,
        );
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_invoker___CcTemplateInstN4absl11FunctionRefIFi12ParamIntViewEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
        f: *const ::core::ffi::c_void,
        param_0: *mut crate::ParamIntView<'static>,
    ) -> ::ffi_11::c_int {
        let f = unsafe {
            ::core::ptr::read_unaligned(f.cast::<*const(dyn::core::ops::Fn(crate::ParamIntView<'static>)->::ffi_11::c_int+::core::marker::Sync+'_)>())
        };
        let param_0 = unsafe { ::core::ptr::read(param_0) };
        (unsafe { &*f })(param_0)
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_invoker___CcTemplateInstN4absl11FunctionRefIFiNS_4SpanIKiEEEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
        f: *const ::core::ffi::c_void,
        param_0: *mut ::_y__y_third_party_y_absl_y_types_x_span::absl::Span<'_, ::ffi_11::c_int>,
    ) -> ::ffi_11::c_int {
        let f = unsafe {
            ::core::ptr::read_unaligned(f.cast::<*const (dyn ::core::ops::Fn(
                ::_y__y_third_party_y_absl_y_types_x_span::absl::Span<'_, ::ffi_11::c_int>,
            ) -> ::ffi_11::c_int
                 + ::core::marker::Sync
                 + '_)>())
        };
        let param_0 = unsafe { ::core::ptr::read(param_0) };
        (unsafe { &*f })(param_0)
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_invoker___CcTemplateInstN4absl11FunctionRefIFiNSt3__u17basic_string_viewIcNS1_11char_traitsIcEEEEEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
        f: *const ::core::ffi::c_void,
        param_0: *mut ::cc_std::std::__u::raw_string_view,
    ) -> ::ffi_11::c_int {
        let f = unsafe {
            ::core::ptr::read_unaligned(f.cast::<*const(dyn::core::ops::Fn(::cc_std::std::__u::raw_string_view)->::ffi_11::c_int+::core::marker::Sync+'_)>())
        };
        let param_0 = unsafe { ::core::ptr::read(param_0) };
        (unsafe { &*f })(param_0)
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_invoker___CcTemplateInstN4absl11FunctionRefIFiR15ThreadSafeStoreEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
        f: *const ::core::ffi::c_void,
        param_0: *mut crate::ThreadSafeStore,
    ) -> ::ffi_11::c_int {
        let f = unsafe {
            ::core::ptr::read_unaligned(f.cast::<*const(dyn::core::ops::Fn(*mut crate::ThreadSafeStore)->::ffi_11::c_int+::core::marker::Sync+'_)>())
        };
        (unsafe { &*f })(param_0)
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_invoker___CcTemplateInstN4absl11FunctionRefIFiRK12ParamIntViewEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
        f: *const ::core::ffi::c_void,
        param_0: *const crate::ParamIntView<'static>,
    ) -> ::ffi_11::c_int {
        let f = unsafe {
            ::core::ptr::read_unaligned(f.cast::<*const(dyn::core::ops::Fn(*const crate::ParamIntView<'static>)->::ffi_11::c_int+::core::marker::Sync+'_)>())
        };
        (unsafe { &*f })(param_0)
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_invoker___CcTemplateInstN4absl11FunctionRefIFiRK15NonUnpinBuilderEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
        f: *const ::core::ffi::c_void,
        param_0: *const crate::NonUnpinBuilder,
    ) -> ::ffi_11::c_int {
        let f = unsafe {
            ::core::ptr::read_unaligned(f.cast::<*const(dyn::core::ops::Fn(*const crate::NonUnpinBuilder)->::ffi_11::c_int+::core::marker::Sync+'_)>())
        };
        (unsafe { &*f })(param_0)
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_invoker___CcTemplateInstN4absl11FunctionRefIFiRK15ThreadSafeStoreEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
        f: *const ::core::ffi::c_void,
        param_0: *const crate::ThreadSafeStore,
    ) -> ::ffi_11::c_int {
        let f = unsafe {
            ::core::ptr::read_unaligned(f.cast::<*const(dyn::core::ops::Fn(*const crate::ThreadSafeStore)->::ffi_11::c_int+::core::marker::Sync+'_)>())
        };
        (unsafe { &*f })(param_0)
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_invoker___CcTemplateInstN4absl11FunctionRefIFiRK8UnpinBoxEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
        f: *const ::core::ffi::c_void,
        param_0: *const crate::UnpinBox,
    ) -> ::ffi_11::c_int {
        let f = unsafe {
            ::core::ptr::read_unaligned(
                f.cast::<*const (dyn ::core::ops::Fn(*const crate::UnpinBox) -> ::ffi_11::c_int
                     + ::core::marker::Sync
                     + '_)>(),
            )
        };
        (unsafe { &*f })(param_0)
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_invoker___CcTemplateInstN4absl11FunctionRefIFvR15NonUnpinBuilderEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
        f: *const ::core::ffi::c_void,
        param_0: *mut crate::NonUnpinBuilder,
    ) {
        let f = unsafe {
            ::core::ptr::read_unaligned(
                f.cast::<*const (dyn ::core::ops::Fn(*mut crate::NonUnpinBuilder)
                     + ::core::marker::Sync
                     + '_)>(),
            )
        };
        (unsafe { &*f })(param_0);
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_invoker___CcTemplateInstN4absl11FunctionRefIFvR8UnpinBoxEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
        f: *const ::core::ffi::c_void,
        param_0: *mut crate::UnpinBox,
    ) {
        let f = unsafe {
            ::core::ptr::read_unaligned(f.cast::<*const(dyn::core::ops::Fn(*mut crate::UnpinBox)+::core::marker::Sync+'_)>())
        };
        (unsafe { &*f })(param_0);
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_invoker___CcTemplateInstN4absl11FunctionRefIFvRK16IncompleteTargetEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
        f: *const ::core::ffi::c_void,
        param_0: *const crate::IncompleteTarget,
    ) {
        let f = unsafe {
            ::core::ptr::read_unaligned(
                f.cast::<*const (dyn ::core::ops::Fn(*const crate::IncompleteTarget)
                     + ::core::marker::Sync
                     + '_)>(),
            )
        };
        (unsafe { &*f })(param_0);
    }
}

const _: () = {
    assert!(::core::mem::size_of::<crate::UnpinBox>() == 4);
    assert!(::core::mem::align_of::<crate::UnpinBox>() == 4);
    static_assertions::assert_impl_all!(crate::UnpinBox: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::UnpinBox: Drop);
    assert!(::core::mem::offset_of!(crate::UnpinBox, value) == 0);
    assert!(::core::mem::size_of::<crate::NonUnpinBuilder>() == 4);
    assert!(::core::mem::align_of::<crate::NonUnpinBuilder>() == 4);
    static_assertions::assert_not_impl_any!(crate::NonUnpinBuilder: Copy,Drop);
    assert!(::core::mem::offset_of!(crate::NonUnpinBuilder, value_) == 0);
    assert!(::core::mem::size_of::<crate::ParamIntView>() == 8);
    assert!(::core::mem::align_of::<crate::ParamIntView>() == 8);
    static_assertions::assert_impl_all!(crate::ParamIntView<'static>: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::ParamIntView<'static>: Drop);
    assert!(::core::mem::offset_of!(crate::ParamIntView, value_) == 0);
    assert!(::core::mem::size_of::<crate::ThreadSafeStore>() == 4);
    assert!(::core::mem::align_of::<crate::ThreadSafeStore>() == 4);
    static_assertions::assert_impl_all!(crate::ThreadSafeStore: Send,Sync);
    static_assertions::assert_not_impl_any!(crate::ThreadSafeStore: Copy,Drop);
    assert!(::core::mem::size_of::<crate::CallbackConfigured>() == 4);
    assert!(::core::mem::align_of::<crate::CallbackConfigured>() == 4);
    static_assertions::assert_impl_all!(crate::CallbackConfigured: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::CallbackConfigured: Drop);
    assert!(::core::mem::offset_of!(crate::CallbackConfigured, value) == 0);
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
};
