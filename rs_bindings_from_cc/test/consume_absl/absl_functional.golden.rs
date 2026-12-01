// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated Rust bindings for the following C++ target:
// //rs_bindings_from_cc/test/consume_absl:absl_functional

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

// error: class `MyOption` could not be bound
//   Class templates are not yet supported

/// Calls the invocable and returns void.
#[inline(always)]
pub fn CallVoidVoid(
    f: ::alloc::boxed::Box<dyn ::core::ops::FnOnce() + ::core::marker::Send + 'static>,
) {
    unsafe {
        crate::detail::__rust_thunk___Z12CallVoidVoidN4absl12AnyInvocableIFvvOEEE(::crubit_support::bridge::unstable_encode!(@::any_invocable::AnyInvocableAbi::<dyn::core::ops::FnOnce()+::core::marker::Send+'static>::new(::alloc::boxed::Box::new(||{ ::core::panic!("moved-from value") }),|raw_any_invocable: ::cc_std::std::unique_ptr<::any_invocable::RawAnyInvocable>|->::alloc::boxed::Box<dyn::core::ops::FnOnce()+::core::marker::Send+'static>{ ::alloc::boxed::Box::new(move||{ unsafe{ crate::detail::__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIFvvOEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fconsume_5fabsl_3aabsl_5ffunctional(::cc_std::std::unique_ptr::as_ptr(&raw_any_invocable)as*mut _) }; }) },),::any_invocable::AnyInvocableAbi<dyn::core::ops::FnOnce()+::core::marker::Send+'static>,f).as_ptr()as*const u8)
    }
}

/// Returns an invocable that returns 42.
#[inline(always)]
pub fn ReturnIntMapper() -> ::alloc::boxed::Box<
    dyn ::core::ops::Fn(::ffi_11::c_int) -> ::ffi_11::c_int
        + ::core::marker::Send
        + ::core::marker::Sync
        + 'static,
> {
    unsafe {
        ::crubit_support::bridge::unstable_return!(@::any_invocable::AnyInvocableAbi::<dyn::core::ops::Fn(::ffi_11::c_int)->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>::new(::alloc::boxed::Box::new(|_: ::ffi_11::c_int|->::ffi_11::c_int{ ::core::panic!("moved-from value") }),|raw_any_invocable: ::cc_std::std::unique_ptr<::any_invocable::RawAnyInvocable>|->::alloc::boxed::Box<dyn::core::ops::Fn(::ffi_11::c_int)->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>{ ::alloc::boxed::Box::new(move|param_0: ::ffi_11::c_int|->::ffi_11::c_int{ unsafe{ crate::detail::__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFiiEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fconsume_5fabsl_3aabsl_5ffunctional(::cc_std::std::unique_ptr::as_ptr(&raw_any_invocable)as*mut _,param_0) } }) },),::any_invocable::AnyInvocableAbi<dyn::core::ops::Fn(::ffi_11::c_int)->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>,|__crubit_return_abi_buffer|{ crate::detail::__rust_thunk___Z15ReturnIntMapperv(__crubit_return_abi_buffer,); })
    }
}

/// Returns an AnyInvocable that takes a MyOption<int> and returns a
/// MyOption<int>.
#[inline(always)]
pub fn MyOptionIntMapper() -> ::alloc::boxed::Box<
    dyn ::core::ops::Fn(crate::MyOption<::ffi_11::c_int>) -> crate::MyOption<::ffi_11::c_int>
        + ::core::marker::Send
        + ::core::marker::Sync
        + 'static,
> {
    unsafe {
        ::crubit_support::bridge::unstable_return!(@::any_invocable::AnyInvocableAbi::<dyn::core::ops::Fn(crate::MyOption<::ffi_11::c_int>)->crate::MyOption<::ffi_11::c_int>+::core::marker::Send+::core::marker::Sync+'static>::new(::alloc::boxed::Box::new(|_: crate::MyOption<::ffi_11::c_int>|->crate::MyOption<::ffi_11::c_int>{ ::core::panic!("moved-from value") }),|raw_any_invocable: ::cc_std::std::unique_ptr<::any_invocable::RawAnyInvocable>|->::alloc::boxed::Box<dyn::core::ops::Fn(crate::MyOption<::ffi_11::c_int>)->crate::MyOption<::ffi_11::c_int>+::core::marker::Send+::core::marker::Sync+'static>{ ::alloc::boxed::Box::new(move|param_0: crate::MyOption<::ffi_11::c_int>|->crate::MyOption<::ffi_11::c_int>{ ::crubit_support::bridge::unstable_return!(@crate::MyOptionAbi(::crubit_support::bridge::transmute_abi::<::core::ffi::c_int>()),crate::MyOptionAbi<::crubit_support::bridge::TransmuteAbi<::core::ffi::c_int>>,|out|{ unsafe{ crate::detail::__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKF8MyOptionIiES2_EEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fconsume_5fabsl_3aabsl_5ffunctional(::cc_std::std::unique_ptr::as_ptr(&raw_any_invocable)as*mut _,::crubit_support::bridge::unstable_encode!(@crate::MyOptionAbi(::crubit_support::bridge::transmute_abi::<::core::ffi::c_int>()),crate::MyOptionAbi<::crubit_support::bridge::TransmuteAbi<::core::ffi::c_int>>,param_0).as_ptr()as*const u8,out) } }) }) },),::any_invocable::AnyInvocableAbi<dyn::core::ops::Fn(crate::MyOption<::ffi_11::c_int>)->crate::MyOption<::ffi_11::c_int>+::core::marker::Send+::core::marker::Sync+'static>,|__crubit_return_abi_buffer|{ crate::detail::__rust_thunk___Z17MyOptionIntMapperv(__crubit_return_abi_buffer,); })
    }
}

/// Returns an AnyInvocable without const qualifier, which Crubit promotes to
/// Fn in Rust.
#[inline(always)]
pub fn ReturnNonConstIntMapper() -> ::alloc::boxed::Box<
    dyn ::core::ops::Fn(::ffi_11::c_int) -> ::ffi_11::c_int
        + ::core::marker::Send
        + ::core::marker::Sync
        + 'static,
> {
    unsafe {
        ::crubit_support::bridge::unstable_return!(@::any_invocable::AnyInvocableAbi::<dyn::core::ops::Fn(::ffi_11::c_int)->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>::new(::alloc::boxed::Box::new(|_: ::ffi_11::c_int|->::ffi_11::c_int{ ::core::panic!("moved-from value") }),|raw_any_invocable: ::cc_std::std::unique_ptr<::any_invocable::RawAnyInvocable>|->::alloc::boxed::Box<dyn::core::ops::Fn(::ffi_11::c_int)->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>{ ::alloc::boxed::Box::new(move|param_0: ::ffi_11::c_int|->::ffi_11::c_int{ unsafe{ crate::detail::__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIFiiEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fconsume_5fabsl_3aabsl_5ffunctional(::cc_std::std::unique_ptr::as_ptr(&raw_any_invocable)as*mut _,param_0) } }) },),::any_invocable::AnyInvocableAbi<dyn::core::ops::Fn(::ffi_11::c_int)->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>,|__crubit_return_abi_buffer|{ crate::detail::__rust_thunk___Z23ReturnNonConstIntMapperv(__crubit_return_abi_buffer,); })
    }
}

/// A type alias to an AnyInvocable becomes a type alias to the bridged Rust
/// type.
pub type IntMapper = ::alloc::boxed::Box<
    dyn ::core::ops::Fn(::ffi_11::c_int) -> ::ffi_11::c_int
        + ::core::marker::Send
        + ::core::marker::Sync
        + 'static,
>;

/// Type aliases are transparent: the parameter is spelled as the bridged Rust
/// type, not as `IntMapper`.
#[inline(always)]
pub fn CallIntMapper(
    f: ::alloc::boxed::Box<
        dyn ::core::ops::Fn(::ffi_11::c_int) -> ::ffi_11::c_int
            + ::core::marker::Send
            + ::core::marker::Sync
            + 'static,
    >,
    i: ::ffi_11::c_int,
) -> ::ffi_11::c_int {
    unsafe {
        crate::detail::__rust_thunk___Z13CallIntMapperN4absl12AnyInvocableIKFiiEEEi(::crubit_support::bridge::unstable_encode!(@::any_invocable::AnyInvocableAbi::<dyn::core::ops::Fn(::ffi_11::c_int)->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>::new(::alloc::boxed::Box::new(|_: ::ffi_11::c_int|->::ffi_11::c_int{ ::core::panic!("moved-from value") }),|raw_any_invocable: ::cc_std::std::unique_ptr<::any_invocable::RawAnyInvocable>|->::alloc::boxed::Box<dyn::core::ops::Fn(::ffi_11::c_int)->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>{ ::alloc::boxed::Box::new(move|param_0: ::ffi_11::c_int|->::ffi_11::c_int{ unsafe{ crate::detail::__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFiiEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fconsume_5fabsl_3aabsl_5ffunctional(::cc_std::std::unique_ptr::as_ptr(&raw_any_invocable)as*mut _,param_0) } }) },),::any_invocable::AnyInvocableAbi<dyn::core::ops::Fn(::ffi_11::c_int)->::ffi_11::c_int+::core::marker::Send+::core::marker::Sync+'static>,f).as_ptr()as*const u8,i)
    }
}

/// Member type aliases to an AnyInvocable also receive bindings.
#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "6Widget"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=Widget")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct Widget {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 1],
}
unsafe impl ::cxx::ExternType for Widget {
    type Id = ::cxx::type_id!("Widget");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("Widget"), crate::Widget);

impl Default for Widget {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN6WidgetC1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

pub mod widget {
    pub type DoneCallback =
        ::alloc::boxed::Box<dyn ::core::ops::FnOnce() + ::core::marker::Send + 'static>;
}

forward_declare::forward_declare!(pub Incomplete = forward_declare::symbol!("Incomplete"));

// error: function `ReturnIncompleteMapper` could not be bound
//   Return type is not supported: Unsupported type 'absl::AnyInvocable<Incomplete (Incomplete) const>': Failed to create bindings for template specialization type absl::AnyInvocable<Incomplete (Incomplete) const>: Return type of callable is incomplete: struct Incomplete

// error: function `CallIncompleteMapper` could not be bound
//   Parameter #0 is not supported: Unsupported type 'absl::AnyInvocable<Incomplete (Incomplete) const>': Failed to create bindings for template specialization type absl::AnyInvocable<Incomplete (Incomplete) const>: Return type of callable is incomplete: struct Incomplete

#[inline(always)]
pub fn InvokeFunctionRef(f: &(dyn ::core::ops::Fn() + ::core::marker::Sync + '_)) {
    unsafe {
        crate::detail::__rust_thunk___Z17InvokeFunctionRefN4absl11FunctionRefIFvvEEE(::crubit_support::bridge::unstable_encode!(@::crubit_support::bridge::FunctionRefAbi::<'_,dyn::core::ops::Fn()+::core::marker::Sync+'_>::new(),::crubit_support::bridge::FunctionRefAbi<'static,dyn::core::ops::Fn()+::core::marker::Sync+'static>,f).as_ptr()as*const u8)
    }
}

#[inline(always)]
pub fn ApplyFunctionRef(
    f: &(dyn ::core::ops::Fn(::ffi_11::c_int) -> ::ffi_11::c_int + ::core::marker::Sync + '_),
    x: ::ffi_11::c_int,
) -> ::ffi_11::c_int {
    unsafe {
        crate::detail::__rust_thunk___Z16ApplyFunctionRefN4absl11FunctionRefIFiiEEEi(::crubit_support::bridge::unstable_encode!(@::crubit_support::bridge::FunctionRefAbi::<'_,dyn::core::ops::Fn(::ffi_11::c_int)->::ffi_11::c_int+::core::marker::Sync+'_>::new(),::crubit_support::bridge::FunctionRefAbi<'static,dyn::core::ops::Fn(::ffi_11::c_int)->::ffi_11::c_int+::core::marker::Sync+'static>,f).as_ptr()as*const u8,x)
    }
}

#[inline(always)]
pub fn ApplyConstFunctionRef(
    f: &(dyn ::core::ops::Fn(::ffi_11::c_int) -> ::ffi_11::c_int + ::core::marker::Sync + '_),
    x: ::ffi_11::c_int,
) -> ::ffi_11::c_int {
    unsafe {
        crate::detail::__rust_thunk___Z21ApplyConstFunctionRefN4absl11FunctionRefIKFiiEEEi(::crubit_support::bridge::unstable_encode!(@::crubit_support::bridge::FunctionRefAbi::<'_,dyn::core::ops::Fn(::ffi_11::c_int)->::ffi_11::c_int+::core::marker::Sync+'_>::new(),::crubit_support::bridge::FunctionRefAbi<'static,dyn::core::ops::Fn(::ffi_11::c_int)->::ffi_11::c_int+::core::marker::Sync+'static>,f).as_ptr()as*const u8,x)
    }
}

// error: type alias `IntTransformRef` could not be bound
//   Type alias for IntTransformRef suppressed due to being a bridge type

#[inline(always)]
pub fn ApplyAliasFunctionRef(
    f: &(dyn ::core::ops::Fn(::ffi_11::c_int) -> ::ffi_11::c_int + ::core::marker::Sync + '_),
    x: ::ffi_11::c_int,
) -> ::ffi_11::c_int {
    unsafe {
        crate::detail::__rust_thunk___Z21ApplyAliasFunctionRefN4absl11FunctionRefIFiiEEEi(::crubit_support::bridge::unstable_encode!(@::crubit_support::bridge::FunctionRefAbi::<'_,dyn::core::ops::Fn(::ffi_11::c_int)->::ffi_11::c_int+::core::marker::Sync+'_>::new(),::crubit_support::bridge::FunctionRefAbi<'static,dyn::core::ops::Fn(::ffi_11::c_int)->::ffi_11::c_int+::core::marker::Sync+'static>,f).as_ptr()as*const u8,x)
    }
}

/// Return-lifetime elision ties the returned reference to `v`, not `pred`.
#[inline(always)]
pub fn FindIf<'v>(
    v: &'v ::ffi_11::c_int,
    pred: &(dyn ::core::ops::Fn(::ffi_11::c_int) -> bool + ::core::marker::Sync + '_),
) -> ::cref::CRef<'v, ::ffi_11::c_int> {
    unsafe {
        crate::detail::__rust_thunk___Z6FindIfRKiN4absl11FunctionRefIFbiEEE(v,::crubit_support::bridge::unstable_encode!(@::crubit_support::bridge::FunctionRefAbi::<'_,dyn::core::ops::Fn(::ffi_11::c_int)->bool+::core::marker::Sync+'_>::new(),::crubit_support::bridge::FunctionRefAbi<'static,dyn::core::ops::Fn(::ffi_11::c_int)->bool+::core::marker::Sync+'static>,pred).as_ptr()as*const u8)
    }
}

/// Constructors taking `absl::FunctionRef` on both `Unpin` (`From`) and
/// `!Unpin` (`CtorNew`) classes.
#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "19UnpinCallbackHolder"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=UnpinCallbackHolder")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct UnpinCallbackHolder {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
    pub value: ::ffi_11::c_int,
}
unsafe impl ::cxx::ExternType for UnpinCallbackHolder {
    type Id = ::cxx::type_id!("UnpinCallbackHolder");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("UnpinCallbackHolder"),
    crate::UnpinCallbackHolder
);

impl<'__unelided> From<&'__unelided (dyn ::core::ops::Fn() + ::core::marker::Sync + '__unelided)>
    for UnpinCallbackHolder
{
    #[inline(always)]
    fn from(
        args: &'__unelided (dyn ::core::ops::Fn() + ::core::marker::Sync + '__unelided),
    ) -> Self {
        let mut f = args;
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN19UnpinCallbackHolderC1EN4absl11FunctionRefIFvvEEE(&raw mut tmp as*mut _,::crubit_support::bridge::unstable_encode!(@::crubit_support::bridge::FunctionRefAbi::<'__unelided,dyn::core::ops::Fn()+::core::marker::Sync+'__unelided>::new(),::crubit_support::bridge::FunctionRefAbi<'static,dyn::core::ops::Fn()+::core::marker::Sync+'static>,f).as_ptr()as*const u8);
            tmp.assume_init()
        }
    }
}
impl<'__unelided>
    ::ctor::CtorNew<&'__unelided (dyn ::core::ops::Fn() + ::core::marker::Sync + '__unelided)>
    for UnpinCallbackHolder
{
    type CtorType = Self;
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(
        args: &'__unelided (dyn ::core::ops::Fn() + ::core::marker::Sync + '__unelided),
    ) -> Self::CtorType {
        <Self as From<&'__unelided(dyn::core::ops::Fn()+::core::marker::Sync+'__unelided)>>::from(args)
    }
}

/// Not Rust-movable: type is neither copyable nor movable
#[::ctor::recursively_pinned]
#[cfi_encoding = "20PinnedCallbackHolder"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=PinnedCallbackHolder")]
pub struct PinnedCallbackHolder {
    __non_field_data: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 0],
    pub value: ::ffi_11::c_int,
}
/// Cannot infer `Sync` because:
/// * the type isn't trivially copyable, so C++ data that isn't represented as a Rust field is stored in `Cell`s, in case it holds `mutable` state
impl !Sync for PinnedCallbackHolder {}
unsafe impl ::cxx::ExternType for PinnedCallbackHolder {
    type Id = ::cxx::type_id!("PinnedCallbackHolder");
    type Kind = ::cxx::kind::Opaque;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("PinnedCallbackHolder"),
    crate::PinnedCallbackHolder
);

impl<'__param_0> ::ctor::Assign<&'__param_0 Self> for PinnedCallbackHolder {
    #[inline(always)]
    fn assign<'__this>(self: ::core::pin::Pin<&'__this mut Self>, __param_0: &'__param_0 Self) {
        unsafe {
            crate::detail::__rust_thunk___ZN20PinnedCallbackHolderaSERKS_(self, __param_0);
        }
    }
}

impl<'__unelided>
    ::ctor::CtorNew<&'__unelided (dyn ::core::ops::Fn() + ::core::marker::Sync + '__unelided)>
    for PinnedCallbackHolder
{
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(
        args: &'__unelided (dyn ::core::ops::Fn() + ::core::marker::Sync + '__unelided),
    ) -> Self::CtorType {
        unsafe {
            ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                let mut f = args;
                crate::detail::__rust_thunk___ZN20PinnedCallbackHolderC1EN4absl11FunctionRefIFvvEEE(__crubit_dest as*mut::core::ffi::c_void,::crubit_support::bridge::unstable_encode!(@::crubit_support::bridge::FunctionRefAbi::<'__unelided,dyn::core::ops::Fn()+::core::marker::Sync+'__unelided>::new(),::crubit_support::bridge::FunctionRefAbi<'static,dyn::core::ops::Fn()+::core::marker::Sync+'static>,f).as_ptr()as*const u8);
            })
        }
    }
}
impl<'__unelided>
    ::ctor::CtorNew<(&'__unelided (dyn ::core::ops::Fn() + ::core::marker::Sync + '__unelided),)>
    for PinnedCallbackHolder
{
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(
        args: (&'__unelided (dyn ::core::ops::Fn() + ::core::marker::Sync + '__unelided),),
    ) -> Self::CtorType {
        let (arg,) = args;
        <Self as ::ctor::CtorNew<
            &'__unelided (dyn ::core::ops::Fn() + ::core::marker::Sync + '__unelided),
        >>::ctor_new(arg)
    }
}

// error: function `ReturnFunctionRef` could not be bound
//   Return type is not supported: borrowed callable type `absl::FunctionRef<void ()>` cannot be used as a return type

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "21StructWithFunctionRef"]
#[repr(C, align(8))]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=StructWithFunctionRef")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct StructWithFunctionRef {
    /// Reason for representing this field as a blob of bytes:
    /// crubit.rs/errors/bridge_field: '&(dyn::core::ops::Fn()+::core::marker::Sync+'_)' is not layout-compatible between Rust and C++.
    pub(crate) f: [::core::mem::MaybeUninit<u8>; 16],
}
/// Cannot infer `Send` because:
/// * field `f` is represented as opaque bytes
impl !Send for StructWithFunctionRef {}
/// Cannot infer `Sync` because:
/// * field `f` is represented as opaque bytes
impl !Sync for StructWithFunctionRef {}
unsafe impl ::cxx::ExternType for StructWithFunctionRef {
    type Id = ::cxx::type_id!("StructWithFunctionRef");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("StructWithFunctionRef"),
    crate::StructWithFunctionRef
);

// error: function `StructWithFunctionRef::operator=` could not be bound
//   Return type is not supported: return type `StructWithFunctionRef&` contains borrowed callable type `absl::FunctionRef<void ()>`, which cannot be used in a return type

// error: function `StructWithFunctionRef::operator=` could not be bound
//   Return type is not supported: return type `StructWithFunctionRef&` contains borrowed callable type `absl::FunctionRef<void ()>`, which cannot be used in a return type

// error: function `MakeStructWithFunctionRef` could not be bound
//   Return type is not supported: return type `StructWithFunctionRef` contains borrowed callable type `absl::FunctionRef<void ()>`, which cannot be used in a return type

// error: function `ReturnMyOptionFunctionRef` could not be bound
//   Return type is not supported: return type `MyOption<class absl::FunctionRef<void ()>>` contains borrowed callable type `absl::FunctionRef<void ()>`, which cannot be used in a return type

// error: class `absl::AnyInvocable` could not be bound
//   Return type of callable is incomplete: struct Incomplete

/// Class template instantiations that aren't named by a C++ type alias.
pub mod zz_template_instantiations {
    // error: class `absl::internal_any_invocable::CoreImpl<false, struct MyOption<int>, struct MyOption<int>>` could not be bound
    //   crubit.rs/errors/unknown_target: the type is defined in
    //     third_party/absl/functional/internal/any_invocable.h
    //   which is not a public header of any Crubit-enabled target that
    //     //rs_bindings_from_cc/test/consume_absl:absl_functional
    //   depends on directly. Either enable Crubit on the library that provides the header,
    //   add that library as a direct dependency (and `#include` the header directly),
    //   or move the type to a public header.
    //   template instantiation is not yet supported

    // error: class `absl::internal_any_invocable::CoreImpl<false, int, int>` could not be bound
    //   crubit.rs/errors/unknown_target: the type is defined in
    //     third_party/absl/functional/internal/any_invocable.h
    //   which is not a public header of any Crubit-enabled target that
    //     //rs_bindings_from_cc/test/consume_absl:absl_functional
    //   depends on directly. Either enable Crubit on the library that provides the header,
    //   add that library as a direct dependency (and `#include` the header directly),
    //   or move the type to a public header.
    //   template instantiation is not yet supported

    // error: class `absl::internal_any_invocable::CoreImpl<false, void>` could not be bound
    //   crubit.rs/errors/unknown_target: the type is defined in
    //     third_party/absl/functional/internal/any_invocable.h
    //   which is not a public header of any Crubit-enabled target that
    //     //rs_bindings_from_cc/test/consume_absl:absl_functional
    //   depends on directly. Either enable Crubit on the library that provides the header,
    //   add that library as a direct dependency (and `#include` the header directly),
    //   or move the type to a public header.
    //   template instantiation is not yet supported
}
mod detail {
    #[allow(unused_imports)]
    use super::*;
    unsafe extern "C" {
        pub(crate) unsafe fn __rust_thunk___Z12CallVoidVoidN4absl12AnyInvocableIFvvOEEE(
            f: *const ::core::ffi::c_uchar,
        );
        pub(crate) unsafe fn __rust_thunk___Z15ReturnIntMapperv(
            __return_abi_buffer: *mut ::core::ffi::c_uchar,
        );
        pub(crate) unsafe fn __rust_thunk___Z17MyOptionIntMapperv(
            __return_abi_buffer: *mut ::core::ffi::c_uchar,
        );
        pub(crate) unsafe fn __rust_thunk___Z23ReturnNonConstIntMapperv(
            __return_abi_buffer: *mut ::core::ffi::c_uchar,
        );
        pub(crate) unsafe fn __rust_thunk___Z13CallIntMapperN4absl12AnyInvocableIKFiiEEEi(
            f: *const ::core::ffi::c_uchar,
            i: ::ffi_11::c_int,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___ZN6WidgetC1Ev(__this: *mut ::core::ffi::c_void);
        pub(crate) unsafe fn __rust_thunk___Z17InvokeFunctionRefN4absl11FunctionRefIFvvEEE(
            f: *const ::core::ffi::c_uchar,
        );
        pub(crate) unsafe fn __rust_thunk___Z16ApplyFunctionRefN4absl11FunctionRefIFiiEEEi(
            f: *const ::core::ffi::c_uchar,
            x: ::ffi_11::c_int,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___Z21ApplyConstFunctionRefN4absl11FunctionRefIKFiiEEEi(
            f: *const ::core::ffi::c_uchar,
            x: ::ffi_11::c_int,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___Z21ApplyAliasFunctionRefN4absl11FunctionRefIFiiEEEi(
            f: *const ::core::ffi::c_uchar,
            x: ::ffi_11::c_int,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___Z6FindIfRKiN4absl11FunctionRefIFbiEEE<'v>(
            v: &'v ::ffi_11::c_int,
            pred: *const ::core::ffi::c_uchar,
        ) -> ::cref::CRef<'v, ::ffi_11::c_int>;
        pub(crate) unsafe fn __rust_thunk___ZN19UnpinCallbackHolderC1EN4absl11FunctionRefIFvvEEE<
            '__unelided,
        >(
            __this: *mut ::core::ffi::c_void,
            f: *const ::core::ffi::c_uchar,
        );
        pub(crate) unsafe fn __rust_thunk___ZN20PinnedCallbackHolderaSERKS_<'__param_0, '__this>(
            __this: ::core::pin::Pin<&'__this mut crate::PinnedCallbackHolder>,
            __param_0: &'__param_0 crate::PinnedCallbackHolder,
        ) -> ::core::pin::Pin<&'__this mut crate::PinnedCallbackHolder>;
        pub(crate) unsafe fn __rust_thunk___ZN20PinnedCallbackHolderC1EN4absl11FunctionRefIFvvEEE<
            '__unelided,
        >(
            __this: *mut ::core::ffi::c_void,
            f: *const ::core::ffi::c_uchar,
        );
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIFiiEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fconsume_5fabsl_3aabsl_5ffunctional(
        f: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn(::ffi_11::c_int) -> ::ffi_11::c_int
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        >,
        param_0: ::ffi_11::c_int,
    ) -> ::ffi_11::c_int {
        (unsafe { &*f })(param_0)
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_manager___CcTemplateInstN4absl12AnyInvocableIFiiEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fconsume_5fabsl_3aabsl_5ffunctional(
        operation: ::dyn_callable_rs::FunctionToCall,
        from: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn(::ffi_11::c_int) -> ::ffi_11::c_int
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        >,
        to: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn(::ffi_11::c_int) -> ::ffi_11::c_int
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
        pub(crate) unsafe fn __crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIFiiEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fconsume_5fabsl_3aabsl_5ffunctional(
            f: *mut ::any_invocable::RawAnyInvocable,
            param_0: ::ffi_11::c_int,
        ) -> ::ffi_11::c_int;
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIFvvOEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fconsume_5fabsl_3aabsl_5ffunctional(
        f: *mut ::alloc::boxed::Box<dyn ::core::ops::FnOnce() + ::core::marker::Send + 'static>,
    ) {
        (unsafe {
            ::core::ptr::replace(
                f,
                ::alloc::boxed::Box::new(|| {
                    ::core::unreachable!("Called FnOnce after it was moved");
                }),
            )
        })();
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_manager___CcTemplateInstN4absl12AnyInvocableIFvvOEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fconsume_5fabsl_3aabsl_5ffunctional(
        operation: ::dyn_callable_rs::FunctionToCall,
        from: *mut ::alloc::boxed::Box<dyn ::core::ops::FnOnce() + ::core::marker::Send + 'static>,
        to: *mut ::alloc::boxed::Box<dyn ::core::ops::FnOnce() + ::core::marker::Send + 'static>,
    ) {
        unsafe {
            ::dyn_callable_rs::manager(operation, from, to);
        }
    }
    unsafe extern "C" {
        pub(crate) unsafe fn __crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIFvvOEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fconsume_5fabsl_3aabsl_5ffunctional(
            f: *mut ::any_invocable::RawAnyInvocable,
        );
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKF8MyOptionIiES2_EEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fconsume_5fabsl_3aabsl_5ffunctional(
        f: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn(
                    crate::MyOption<::ffi_11::c_int>,
                ) -> crate::MyOption<::ffi_11::c_int>
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        >,
        param_0: *mut ::core::ffi::c_uchar,
        bridge_buffer: *mut ::core::ffi::c_uchar,
    ) {
        let param_0 = unsafe {
            ::crubit_support::bridge::internal::decode(
                crate::MyOptionAbi(::crubit_support::bridge::transmute_abi::<::core::ffi::c_int>()),
                param_0,
            )
        };
        unsafe {
            ::crubit_support::bridge::internal::encode(
                crate::MyOptionAbi(::crubit_support::bridge::transmute_abi::<::core::ffi::c_int>()),
                bridge_buffer,
                (unsafe { &*f })(param_0),
            )
        };
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_manager___CcTemplateInstN4absl12AnyInvocableIKF8MyOptionIiES2_EEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fconsume_5fabsl_3aabsl_5ffunctional(
        operation: ::dyn_callable_rs::FunctionToCall,
        from: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn(
                    crate::MyOption<::ffi_11::c_int>,
                ) -> crate::MyOption<::ffi_11::c_int>
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        >,
        to: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn(
                    crate::MyOption<::ffi_11::c_int>,
                ) -> crate::MyOption<::ffi_11::c_int>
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
        pub(crate) unsafe fn __crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKF8MyOptionIiES2_EEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fconsume_5fabsl_3aabsl_5ffunctional(
            f: *mut ::any_invocable::RawAnyInvocable,
            param_0: *const ::core::ffi::c_uchar,
            out: *mut ::core::ffi::c_uchar,
        );
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKFiiEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fconsume_5fabsl_3aabsl_5ffunctional(
        f: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn(::ffi_11::c_int) -> ::ffi_11::c_int
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        >,
        param_0: ::ffi_11::c_int,
    ) -> ::ffi_11::c_int {
        (unsafe { &*f })(param_0)
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_manager___CcTemplateInstN4absl12AnyInvocableIKFiiEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fconsume_5fabsl_3aabsl_5ffunctional(
        operation: ::dyn_callable_rs::FunctionToCall,
        from: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn(::ffi_11::c_int) -> ::ffi_11::c_int
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        >,
        to: *mut ::alloc::boxed::Box<
            dyn ::core::ops::Fn(::ffi_11::c_int) -> ::ffi_11::c_int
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
        pub(crate) unsafe fn __crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFiiEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fconsume_5fabsl_3aabsl_5ffunctional(
            f: *mut ::any_invocable::RawAnyInvocable,
            param_0: ::ffi_11::c_int,
        ) -> ::ffi_11::c_int;
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_invoker___CcTemplateInstN4absl11FunctionRefIFbiEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fconsume_5fabsl_3aabsl_5ffunctional(
        f: *const ::core::ffi::c_void,
        param_0: ::ffi_11::c_int,
    ) -> bool {
        let f = unsafe {
            ::core::ptr::read_unaligned(f.cast::<*const(dyn::core::ops::Fn(::ffi_11::c_int)->bool+::core::marker::Sync+'_)>())
        };
        (unsafe { &*f })(param_0)
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_invoker___CcTemplateInstN4absl11FunctionRefIFiiEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fconsume_5fabsl_3aabsl_5ffunctional(
        f: *const ::core::ffi::c_void,
        param_0: ::ffi_11::c_int,
    ) -> ::ffi_11::c_int {
        let f = unsafe {
            ::core::ptr::read_unaligned(
                f.cast::<*const (dyn ::core::ops::Fn(::ffi_11::c_int) -> ::ffi_11::c_int
                     + ::core::marker::Sync
                     + '_)>(),
            )
        };
        (unsafe { &*f })(param_0)
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_invoker___CcTemplateInstN4absl11FunctionRefIFvvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fconsume_5fabsl_3aabsl_5ffunctional(
        f: *const ::core::ffi::c_void,
    ) {
        let f = unsafe {
            ::core::ptr::read_unaligned(
                f.cast::<*const (dyn ::core::ops::Fn() + ::core::marker::Sync + '_)>(),
            )
        };
        (unsafe { &*f })();
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn __crubit_invoker___CcTemplateInstN4absl11FunctionRefIKFiiEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fconsume_5fabsl_3aabsl_5ffunctional(
        f: *const ::core::ffi::c_void,
        param_0: ::ffi_11::c_int,
    ) -> ::ffi_11::c_int {
        let f = unsafe {
            ::core::ptr::read_unaligned(
                f.cast::<*const (dyn ::core::ops::Fn(::ffi_11::c_int) -> ::ffi_11::c_int
                     + ::core::marker::Sync
                     + '_)>(),
            )
        };
        (unsafe { &*f })(param_0)
    }
}

const _: () = {
    assert!(::core::mem::size_of::<crate::Widget>() == 1);
    assert!(::core::mem::align_of::<crate::Widget>() == 1);
    static_assertions::assert_impl_all!(crate::Widget: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::Widget: Drop);

    assert!(::core::mem::size_of::<crate::UnpinCallbackHolder>() == 4);
    assert!(::core::mem::align_of::<crate::UnpinCallbackHolder>() == 4);
    static_assertions::assert_impl_all!(crate::UnpinCallbackHolder: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::UnpinCallbackHolder: Drop);
    assert!(::core::mem::offset_of!(crate::UnpinCallbackHolder, value) == 0);
    assert!(::core::mem::size_of::<crate::PinnedCallbackHolder>() == 4);
    assert!(::core::mem::align_of::<crate::PinnedCallbackHolder>() == 4);
    static_assertions::assert_not_impl_any!(crate::PinnedCallbackHolder: Copy,Drop);
    assert!(::core::mem::offset_of!(crate::PinnedCallbackHolder, value) == 0);
    assert!(::core::mem::size_of::<crate::StructWithFunctionRef>() == 16);
    assert!(::core::mem::align_of::<crate::StructWithFunctionRef>() == 8);
    static_assertions::assert_impl_all!(crate::StructWithFunctionRef: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::StructWithFunctionRef: Drop);
    assert!(::core::mem::offset_of!(crate::StructWithFunctionRef, f) == 0);
};
