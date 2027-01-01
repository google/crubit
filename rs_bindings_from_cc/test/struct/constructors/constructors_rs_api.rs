// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated Rust bindings for the following C++ target:
// //rs_bindings_from_cc/test/struct/constructors:constructors

#![rustfmt::skip]
#![feature(cfi_encoding, custom_inner_attributes, impl_trait_in_assoc_type, negative_impls)]
#![allow(stable_features)]
#![allow(improper_ctypes)]
#![allow(nonstandard_style)]
#![allow(unused)]
#![allow(deprecated)]
#![allow(unknown_lints, suspicious_runtime_symbol_definitions)]
#![deny(warnings)]
/// `[[clang::trivial_abi]]` is used so that `is_rust_movable` doesn't prevent
/// generating bindings for constructors, even though the presence of a
/// user-defined copy constructor technically means that the struct below
/// is non-trivial.
#[cfi_encoding = "34StructWithUserProvidedConstructors"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=StructWithUserProvidedConstructors")]
pub struct StructWithUserProvidedConstructors {
    __non_field_data: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 0],
    pub int_field: ::ffi_11::c_int,
}
/// Cannot infer `Sync` because:
/// * the type isn't trivially copyable, so C++ data that isn't represented as a Rust field is stored in `Cell`s, in case it holds `mutable` state
impl !Sync for StructWithUserProvidedConstructors {}
unsafe impl ::cxx::ExternType for StructWithUserProvidedConstructors {
    type Id = ::cxx::type_id!("StructWithUserProvidedConstructors");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("StructWithUserProvidedConstructors"),
    crate::StructWithUserProvidedConstructors
);

impl<'__param_0> ::ctor::UnpinAssign<&'__param_0 Self> for StructWithUserProvidedConstructors {
    #[inline(always)]
    fn unpin_assign<'__this>(&'__this mut self, __param_0: &'__param_0 Self) {
        unsafe {
            crate::detail::__rust_thunk___ZN34StructWithUserProvidedConstructorsaSERKS_(
                self, __param_0,
            );
        }
    }
}

/// `impl Default for StructWithUserProvidedConstructors { /*...*/ }`.
impl Default for StructWithUserProvidedConstructors {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN34StructWithUserProvidedConstructorsC1Ev(
                &raw mut tmp as *mut _,
            );
            tmp.assume_init()
        }
    }
}

/// `impl Clone for StructWithUserProvidedConstructors { /*...*/ }`.
impl Clone for StructWithUserProvidedConstructors {
    #[inline(always)]
    fn clone<'__param_0>(&'__param_0 self) -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN34StructWithUserProvidedConstructorsC1ERKS_(
                &raw mut tmp as *mut _,
                self,
            );
            tmp.assume_init()
        }
    }
    fn clone_from(&mut self, other: &Self) {
        use ::ctor::UnpinAssign;
        self.unpin_assign(other);
    }
}

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "39StructWithExplicitConversionConstructor"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=StructWithExplicitConversionConstructor")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct StructWithExplicitConversionConstructor {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
    pub int_field: ::ffi_11::c_int,
}
unsafe impl ::cxx::ExternType for StructWithExplicitConversionConstructor {
    type Id = ::cxx::type_id!("StructWithExplicitConversionConstructor");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("StructWithExplicitConversionConstructor"),
    crate::StructWithExplicitConversionConstructor
);

/// Testing `impl From<int> for /*...*/` when the constructor is `explicit`.
impl From<::ffi_11::c_int> for StructWithExplicitConversionConstructor {
    #[inline(always)]
    fn from(args: ::ffi_11::c_int) -> Self {
        let mut i = args;
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN39StructWithExplicitConversionConstructorC1Ei(
                &raw mut tmp as *mut _,
                i,
            );
            tmp.assume_init()
        }
    }
}
impl ::ctor::CtorNew<::ffi_11::c_int> for StructWithExplicitConversionConstructor {
    type CtorType = Self;
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: ::ffi_11::c_int) -> Self::CtorType {
        <Self as From<::ffi_11::c_int>>::from(args)
    }
}

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "30StructWithMultipleConstructors"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=StructWithMultipleConstructors")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct StructWithMultipleConstructors {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
    pub int_field: ::ffi_11::c_int,
}
unsafe impl ::cxx::ExternType for StructWithMultipleConstructors {
    type Id = ::cxx::type_id!("StructWithMultipleConstructors");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("StructWithMultipleConstructors"),
    crate::StructWithMultipleConstructors
);

impl From<::ffi_11::c_int> for StructWithMultipleConstructors {
    #[inline(always)]
    fn from(args: ::ffi_11::c_int) -> Self {
        let mut i = args;
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN30StructWithMultipleConstructorsC1Ei(
                &raw mut tmp as *mut _,
                i,
            );
            tmp.assume_init()
        }
    }
}
impl ::ctor::CtorNew<::ffi_11::c_int> for StructWithMultipleConstructors {
    type CtorType = Self;
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: ::ffi_11::c_int) -> Self::CtorType {
        <Self as From<::ffi_11::c_int>>::from(args)
    }
}

impl From<(::ffi_11::c_int, ::ffi_11::c_int)> for StructWithMultipleConstructors {
    #[inline(always)]
    fn from(args: (::ffi_11::c_int, ::ffi_11::c_int)) -> Self {
        let (mut i, mut j) = args;
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN30StructWithMultipleConstructorsC1Eii(
                &raw mut tmp as *mut _,
                i,
                j,
            );
            tmp.assume_init()
        }
    }
}
impl ::ctor::CtorNew<(::ffi_11::c_int, ::ffi_11::c_int)> for StructWithMultipleConstructors {
    type CtorType = Self;
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: (::ffi_11::c_int, ::ffi_11::c_int)) -> Self::CtorType {
        <Self as From<(::ffi_11::c_int, ::ffi_11::c_int)>>::from(args)
    }
}

impl From<(::ffi_11::c_int, ::ffi_11::c_int, ::ffi_11::c_int)> for StructWithMultipleConstructors {
    #[inline(always)]
    fn from(args: (::ffi_11::c_int, ::ffi_11::c_int, ::ffi_11::c_int)) -> Self {
        let (mut i, mut j, mut k) = args;
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN30StructWithMultipleConstructorsC1Eiii(
                &raw mut tmp as *mut _,
                i,
                j,
                k,
            );
            tmp.assume_init()
        }
    }
}
impl ::ctor::CtorNew<(::ffi_11::c_int, ::ffi_11::c_int, ::ffi_11::c_int)>
    for StructWithMultipleConstructors
{
    type CtorType = Self;
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: (::ffi_11::c_int, ::ffi_11::c_int, ::ffi_11::c_int)) -> Self::CtorType {
        <Self as From<(::ffi_11::c_int, ::ffi_11::c_int, ::ffi_11::c_int)>>::from(args)
    }
}

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "39StructWithImplicitConversionConstructor"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=StructWithImplicitConversionConstructor")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct StructWithImplicitConversionConstructor {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
    pub int_field: ::ffi_11::c_int,
}
unsafe impl ::cxx::ExternType for StructWithImplicitConversionConstructor {
    type Id = ::cxx::type_id!("StructWithImplicitConversionConstructor");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("StructWithImplicitConversionConstructor"),
    crate::StructWithImplicitConversionConstructor
);

/// Testing `impl From<int> for /*...*/` when the constructor is *not* `explicit`.
impl From<::ffi_11::c_int> for StructWithImplicitConversionConstructor {
    #[inline(always)]
    fn from(args: ::ffi_11::c_int) -> Self {
        let mut i = args;
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN39StructWithImplicitConversionConstructorC1Ei(
                &raw mut tmp as *mut _,
                i,
            );
            tmp.assume_init()
        }
    }
}
impl ::ctor::CtorNew<::ffi_11::c_int> for StructWithImplicitConversionConstructor {
    type CtorType = Self;
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: ::ffi_11::c_int) -> Self::CtorType {
        <Self as From<::ffi_11::c_int>>::from(args)
    }
}

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "17OtherSimpleStruct"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=OtherSimpleStruct")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct OtherSimpleStruct {
    pub int_field: ::ffi_11::c_int,
}
unsafe impl ::cxx::ExternType for OtherSimpleStruct {
    type Id = ::cxx::type_id!("OtherSimpleStruct");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("OtherSimpleStruct"),
    crate::OtherSimpleStruct
);

impl Default for OtherSimpleStruct {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN17OtherSimpleStructC1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "41StructWithImplicitConversionFromReference"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=StructWithImplicitConversionFromReference")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct StructWithImplicitConversionFromReference {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
    pub int_field: ::ffi_11::c_int,
}
unsafe impl ::cxx::ExternType for StructWithImplicitConversionFromReference {
    type Id = ::cxx::type_id!("StructWithImplicitConversionFromReference");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("StructWithImplicitConversionFromReference"),
    crate::StructWithImplicitConversionFromReference
);

/// Testing `impl<'b> From<&'b OtherSimpleStruct> for /*...*/`.
impl<'other> From<&'other crate::OtherSimpleStruct> for StructWithImplicitConversionFromReference {
    #[inline(always)]
    fn from(args: &'other crate::OtherSimpleStruct) -> Self {
        let mut other = args;
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN41StructWithImplicitConversionFromReferenceC1ERK17OtherSimpleStruct(&raw mut tmp as*mut _,other);
            tmp.assume_init()
        }
    }
}
impl<'other> ::ctor::CtorNew<&'other crate::OtherSimpleStruct>
    for StructWithImplicitConversionFromReference
{
    type CtorType = Self;
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: &'other crate::OtherSimpleStruct) -> Self::CtorType {
        <Self as From<&'other crate::OtherSimpleStruct>>::from(args)
    }
}

/// Inline-defined constructors test that thunks are properly implemented by
/// `generate_rs_api_impl`.
#[cfi_encoding = "28StructWithInlineConstructors"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=StructWithInlineConstructors")]
pub struct StructWithInlineConstructors {
    __non_field_data: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 0],
    pub int_field: ::ffi_11::c_int,
}
/// Cannot infer `Sync` because:
/// * the type isn't trivially copyable, so C++ data that isn't represented as a Rust field is stored in `Cell`s, in case it holds `mutable` state
impl !Sync for StructWithInlineConstructors {}
unsafe impl ::cxx::ExternType for StructWithInlineConstructors {
    type Id = ::cxx::type_id!("StructWithInlineConstructors");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("StructWithInlineConstructors"),
    crate::StructWithInlineConstructors
);

impl<'__param_0> ::ctor::UnpinAssign<&'__param_0 Self> for StructWithInlineConstructors {
    #[inline(always)]
    fn unpin_assign<'__this>(&'__this mut self, __param_0: &'__param_0 Self) {
        unsafe {
            crate::detail::__rust_thunk___ZN28StructWithInlineConstructorsaSERKS_(self, __param_0);
        }
    }
}

impl Default for StructWithInlineConstructors {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN28StructWithInlineConstructorsC1Ev(
                &raw mut tmp as *mut _,
            );
            tmp.assume_init()
        }
    }
}

impl Clone for StructWithInlineConstructors {
    #[inline(always)]
    fn clone<'other>(&'other self) -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN28StructWithInlineConstructorsC1ERKS_(
                &raw mut tmp as *mut _,
                self,
            );
            tmp.assume_init()
        }
    }
    fn clone_from(&mut self, other: &Self) {
        use ::ctor::UnpinAssign;
        self.unpin_assign(other);
    }
}

impl From<::ffi_11::c_int> for StructWithInlineConstructors {
    #[inline(always)]
    fn from(args: ::ffi_11::c_int) -> Self {
        let mut i = args;
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN28StructWithInlineConstructorsC1Ei(
                &raw mut tmp as *mut _,
                i,
            );
            tmp.assume_init()
        }
    }
}
impl ::ctor::CtorNew<::ffi_11::c_int> for StructWithInlineConstructors {
    type CtorType = Self;
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: ::ffi_11::c_int) -> Self::CtorType {
        <Self as From<::ffi_11::c_int>>::from(args)
    }
}

/// Not Rust-movable: type is neither copyable nor movable
#[::ctor::recursively_pinned]
#[cfi_encoding = "29StructWithDeletedConstructors"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=StructWithDeletedConstructors")]
pub struct StructWithDeletedConstructors {
    __non_field_data: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 0],
    pub int_field: ::ffi_11::c_int,
}
/// Cannot infer `Sync` because:
/// * the type isn't trivially copyable, so C++ data that isn't represented as a Rust field is stored in `Cell`s, in case it holds `mutable` state
impl !Sync for StructWithDeletedConstructors {}
unsafe impl ::cxx::ExternType for StructWithDeletedConstructors {
    type Id = ::cxx::type_id!("StructWithDeletedConstructors");
    type Kind = ::cxx::kind::Opaque;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("StructWithDeletedConstructors"),
    crate::StructWithDeletedConstructors
);

impl<'__param_0> ::ctor::Assign<&'__param_0 Self> for StructWithDeletedConstructors {
    #[inline(always)]
    fn assign<'__this>(self: ::core::pin::Pin<&'__this mut Self>, __param_0: &'__param_0 Self) {
        unsafe {
            crate::detail::__rust_thunk___ZN29StructWithDeletedConstructorsaSERKS_(self, __param_0);
        }
    }
}

/// Not Rust-movable: the copy constructor is user-provided; annotate the type with CRUBIT_UNSAFE_BITWISE_RELOCATABLE if a memcpy move is sound
#[::ctor::recursively_pinned]
#[cfi_encoding = "29StructWithPrivateConstructors"]
#[repr(C, align(4))]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=StructWithPrivateConstructors")]
pub struct StructWithPrivateConstructors {
    __non_field_data: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 0],
    /// Reason for representing this field as a blob of bytes:
    /// Types of non-public C++ fields can be elided away
    pub(crate) int_field: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 4],
}
/// Cannot infer `Send` because:
/// * field `int_field` is represented as opaque bytes
impl !Send for StructWithPrivateConstructors {}
/// Cannot infer `Sync` because:
/// * field `int_field` is represented as opaque bytes
impl !Sync for StructWithPrivateConstructors {}
unsafe impl ::cxx::ExternType for StructWithPrivateConstructors {
    type Id = ::cxx::type_id!("StructWithPrivateConstructors");
    type Kind = ::cxx::kind::Opaque;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("StructWithPrivateConstructors"),
    crate::StructWithPrivateConstructors
);

impl<'__param_0> ::ctor::Assign<&'__param_0 Self> for StructWithPrivateConstructors {
    #[inline(always)]
    fn assign<'__this>(self: ::core::pin::Pin<&'__this mut Self>, __param_0: &'__param_0 Self) {
        unsafe {
            crate::detail::__rust_thunk___ZN29StructWithPrivateConstructorsaSERKS_(self, __param_0);
        }
    }
}

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "41StructWithExplicitlyDefaultedConstructors"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=StructWithExplicitlyDefaultedConstructors")]
pub struct StructWithExplicitlyDefaultedConstructors {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
    pub field_with_explicit_initializer: ::ffi_11::c_int,
    pub field_with_no_initializer: ::ffi_11::c_int,
}
unsafe impl ::cxx::ExternType for StructWithExplicitlyDefaultedConstructors {
    type Id = ::cxx::type_id!("StructWithExplicitlyDefaultedConstructors");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("StructWithExplicitlyDefaultedConstructors"),
    crate::StructWithExplicitlyDefaultedConstructors
);

impl Default for StructWithExplicitlyDefaultedConstructors {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN41StructWithExplicitlyDefaultedConstructorsC1Ev(
                &raw mut tmp as *mut _,
            );
            tmp.assume_init()
        }
    }
}

/// TODO(lukasza): Add StructWithImplicitlyDefaultedConstructor test (or is
///                that just testing the compiler and therefore not useful?).
///
/// Not Rust-movable: destructor is user-provided; annotate the type with CRUBIT_UNSAFE_BITWISE_RELOCATABLE if a memcpy move is sound
#[::ctor::recursively_pinned(PinnedDrop)]
#[cfi_encoding = "32NonTrivialStructWithConstructors"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=NonTrivialStructWithConstructors")]
pub struct NonTrivialStructWithConstructors {
    __non_field_data: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 0],
    pub int_field: ::ffi_11::c_int,
}
/// Cannot infer `Sync` because:
/// * the type isn't trivially copyable, so C++ data that isn't represented as a Rust field is stored in `Cell`s, in case it holds `mutable` state
impl !Sync for NonTrivialStructWithConstructors {}
unsafe impl ::cxx::ExternType for NonTrivialStructWithConstructors {
    type Id = ::cxx::type_id!("NonTrivialStructWithConstructors");
    type Kind = ::cxx::kind::Opaque;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("NonTrivialStructWithConstructors"),
    crate::NonTrivialStructWithConstructors
);

impl<'__param_0> ::ctor::CtorNew<&'__param_0 Self> for NonTrivialStructWithConstructors {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: &'__param_0 Self) -> Self::CtorType {
        unsafe {
            ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                let mut __param_0 = args;
                crate::detail::__rust_thunk___ZN32NonTrivialStructWithConstructorsC1ERKS_(
                    __crubit_dest as *mut ::core::ffi::c_void,
                    __param_0,
                );
            })
        }
    }
}
impl<'__param_0> ::ctor::CtorNew<(&'__param_0 Self,)> for NonTrivialStructWithConstructors {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: (&'__param_0 Self,)) -> Self::CtorType {
        let (arg,) = args;
        <Self as ::ctor::CtorNew<&'__param_0 Self>>::ctor_new(arg)
    }
}

impl<'__param_0> ::ctor::Assign<&'__param_0 Self> for NonTrivialStructWithConstructors {
    #[inline(always)]
    fn assign<'__this>(self: ::core::pin::Pin<&'__this mut Self>, __param_0: &'__param_0 Self) {
        unsafe {
            crate::detail::__rust_thunk___ZN32NonTrivialStructWithConstructorsaSERKS_(
                self, __param_0,
            );
        }
    }
}

impl ::ctor::CtorNew<()> for NonTrivialStructWithConstructors {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: ()) -> Self::CtorType {
        unsafe {
            ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                let () = args;
                crate::detail::__rust_thunk___ZN32NonTrivialStructWithConstructorsC1Ev(
                    __crubit_dest as *mut ::core::ffi::c_void,
                );
            })
        }
    }
}

impl ::ctor::CtorNew<::ffi_11::c_int> for NonTrivialStructWithConstructors {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: ::ffi_11::c_int) -> Self::CtorType {
        unsafe {
            ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                let mut __param_0 = args;
                crate::detail::__rust_thunk___ZN32NonTrivialStructWithConstructorsC1Ei(
                    __crubit_dest as *mut ::core::ffi::c_void,
                    __param_0,
                );
            })
        }
    }
}
impl ::ctor::CtorNew<(::ffi_11::c_int,)> for NonTrivialStructWithConstructors {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: (::ffi_11::c_int,)) -> Self::CtorType {
        let (arg,) = args;
        <Self as ::ctor::CtorNew<::ffi_11::c_int>>::ctor_new(arg)
    }
}

/// Presence of a user-defined destructor makes this struct non-trivial.
impl ::ctor::PinnedDrop for NonTrivialStructWithConstructors {
    #[inline(always)]
    unsafe fn pinned_drop<'__this>(self: ::core::pin::Pin<&'__this mut Self>) {
        unsafe { crate::detail::__rust_thunk___ZN32NonTrivialStructWithConstructorsD1Ev(self) }
    }
}

/// # Safety
///
/// To call a function that accepts this type, you must uphold these requirements:
/// * Document why the following public unsafe fields of this type cannot be misused by callee:
///   * `ptr_field`: raw pointer
#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "27StructWithUnsafeConstructor"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=StructWithUnsafeConstructor")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct StructWithUnsafeConstructor {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
    pub ptr_field: *mut ::ffi_11::c_int,
}
unsafe impl ::cxx::ExternType for StructWithUnsafeConstructor {
    type Id = ::cxx::type_id!("StructWithUnsafeConstructor");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("StructWithUnsafeConstructor"),
    crate::StructWithUnsafeConstructor
);

/// # Safety
///
/// The caller must ensure that the following unsafe arguments are not misused by the function:
/// * `p`: raw pointer
impl ::ctor::UnsafeFrom<*mut ::ffi_11::c_int> for StructWithUnsafeConstructor {
    #[inline(always)]
    unsafe fn unsafe_from(args: *mut ::ffi_11::c_int) -> Self {
        let mut p = args;
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN27StructWithUnsafeConstructorC1EPi(
                &raw mut tmp as *mut _,
                p,
            );
            tmp.assume_init()
        }
    }
}
impl ::ctor::UnsafeCtorNew<*mut ::ffi_11::c_int> for StructWithUnsafeConstructor {
    type CtorType = Self;
    type Error = ::ctor::Infallible;
    #[inline(always)]
    unsafe fn ctor_new(args: *mut ::ffi_11::c_int) -> Self::CtorType {
        unsafe { <Self as ::ctor::UnsafeFrom<*mut ::ffi_11::c_int>>::unsafe_from(args) }
    }
}

/// Not Rust-movable: destructor is user-provided; annotate the type with CRUBIT_UNSAFE_BITWISE_RELOCATABLE if a memcpy move is sound
#[::ctor::recursively_pinned(PinnedDrop)]
#[cfi_encoding = "47NonTrivialStructWithAnnotatedUnsafeConstructors"]
#[repr(C)]
#[cfg_attr(
    not(doc),
    doc = "CRUBIT_ANNOTATE: cpp_type=NonTrivialStructWithAnnotatedUnsafeConstructors"
)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct NonTrivialStructWithAnnotatedUnsafeConstructors {
    __non_field_data: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 0],
    pub int_field: ::ffi_11::c_int,
}
/// Cannot infer `Sync` because:
/// * the type isn't trivially copyable, so C++ data that isn't represented as a Rust field is stored in `Cell`s, in case it holds `mutable` state
impl !Sync for NonTrivialStructWithAnnotatedUnsafeConstructors {}
unsafe impl ::cxx::ExternType for NonTrivialStructWithAnnotatedUnsafeConstructors {
    type Id = ::cxx::type_id!("NonTrivialStructWithAnnotatedUnsafeConstructors");
    type Kind = ::cxx::kind::Opaque;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("NonTrivialStructWithAnnotatedUnsafeConstructors"),
    crate::NonTrivialStructWithAnnotatedUnsafeConstructors
);

/// # Safety
///
/// The C++ function is explicitly annotated as unsafe. Ensure that its safety requirements are upheld.
impl ::ctor::UnsafeCtorNew<()> for NonTrivialStructWithAnnotatedUnsafeConstructors {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    unsafe fn ctor_new(args: ()) -> Self::CtorType {
        unsafe {
            ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                let () = args;
                crate::detail::__rust_thunk___ZN47NonTrivialStructWithAnnotatedUnsafeConstructorsC1Ev(__crubit_dest as*mut::core::ffi::c_void);
            })
        }
    }
}

/// # Safety
///
/// The C++ function is explicitly annotated as unsafe. Ensure that its safety requirements are upheld.
impl ::ctor::UnsafeCtorNew<::ffi_11::c_int> for NonTrivialStructWithAnnotatedUnsafeConstructors {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    unsafe fn ctor_new(args: ::ffi_11::c_int) -> Self::CtorType {
        unsafe {
            ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                let mut i = args;
                crate::detail::__rust_thunk___ZN47NonTrivialStructWithAnnotatedUnsafeConstructorsC1Ei(__crubit_dest as*mut::core::ffi::c_void,i);
            })
        }
    }
}
impl ::ctor::UnsafeCtorNew<(::ffi_11::c_int,)> for NonTrivialStructWithAnnotatedUnsafeConstructors {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    unsafe fn ctor_new(args: (::ffi_11::c_int,)) -> Self::CtorType {
        let (arg,) = args;
        unsafe { <Self as ::ctor::UnsafeCtorNew<::ffi_11::c_int>>::ctor_new(arg) }
    }
}

/// # Safety
///
/// The C++ function is explicitly annotated as unsafe. Ensure that its safety requirements are upheld.
impl ::ctor::UnsafeCtorNew<(::ffi_11::c_int, ::ffi_11::c_int)>
    for NonTrivialStructWithAnnotatedUnsafeConstructors
{
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    unsafe fn ctor_new(args: (::ffi_11::c_int, ::ffi_11::c_int)) -> Self::CtorType {
        unsafe {
            ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                let (mut i, mut j) = args;
                crate::detail::__rust_thunk___ZN47NonTrivialStructWithAnnotatedUnsafeConstructorsC1Eii(__crubit_dest as*mut::core::ffi::c_void,i,j);
            })
        }
    }
}

impl ::ctor::CtorNew<*const ::ffi_11::c_int> for NonTrivialStructWithAnnotatedUnsafeConstructors {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: *const ::ffi_11::c_int) -> Self::CtorType {
        unsafe {
            ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                let mut p = args;
                crate::detail::__rust_thunk___ZN47NonTrivialStructWithAnnotatedUnsafeConstructorsC1EPKi(__crubit_dest as*mut::core::ffi::c_void,p);
            })
        }
    }
}
impl ::ctor::CtorNew<(*const ::ffi_11::c_int,)>
    for NonTrivialStructWithAnnotatedUnsafeConstructors
{
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: (*const ::ffi_11::c_int,)) -> Self::CtorType {
        let (arg,) = args;
        <Self as ::ctor::CtorNew<*const ::ffi_11::c_int>>::ctor_new(arg)
    }
}

// error: constructor `NonTrivialStructWithAnnotatedUnsafeConstructors::NonTrivialStructWithAnnotatedUnsafeConstructors` could not be bound
//   Copy and move constructors cannot be `unsafe`, but an explicit unsafe annotation was provided.

// error: constructor `NonTrivialStructWithAnnotatedUnsafeConstructors::NonTrivialStructWithAnnotatedUnsafeConstructors` could not be bound
//   Copy and move constructors cannot be `unsafe`, but an explicit unsafe annotation was provided.

impl ::ctor::PinnedDrop for NonTrivialStructWithAnnotatedUnsafeConstructors {
    #[inline(always)]
    unsafe fn pinned_drop<'__this>(self: ::core::pin::Pin<&'__this mut Self>) {
        unsafe {
            crate::detail::__rust_thunk___ZN47NonTrivialStructWithAnnotatedUnsafeConstructorsD1Ev(
                self,
            )
        }
    }
}

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "37StructWithAnnotatedUnsafeConstructors"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=StructWithAnnotatedUnsafeConstructors")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct StructWithAnnotatedUnsafeConstructors {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
    pub int_field: ::ffi_11::c_int,
}
unsafe impl ::cxx::ExternType for StructWithAnnotatedUnsafeConstructors {
    type Id = ::cxx::type_id!("StructWithAnnotatedUnsafeConstructors");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("StructWithAnnotatedUnsafeConstructors"),
    crate::StructWithAnnotatedUnsafeConstructors
);

/// # Safety
///
/// The C++ function is explicitly annotated as unsafe. Ensure that its safety requirements are upheld.
impl ::ctor::UnsafeFrom<()> for StructWithAnnotatedUnsafeConstructors {
    #[inline(always)]
    unsafe fn unsafe_from(args: ()) -> Self {
        let () = args;
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN37StructWithAnnotatedUnsafeConstructorsC1Ev(
                &raw mut tmp as *mut _,
            );
            tmp.assume_init()
        }
    }
}
impl ::ctor::UnsafeCtorNew<()> for StructWithAnnotatedUnsafeConstructors {
    type CtorType = Self;
    type Error = ::ctor::Infallible;
    #[inline(always)]
    unsafe fn ctor_new(args: ()) -> Self::CtorType {
        unsafe { <Self as ::ctor::UnsafeFrom<()>>::unsafe_from(args) }
    }
}

/// # Safety
///
/// The C++ function is explicitly annotated as unsafe. Ensure that its safety requirements are upheld.
impl ::ctor::UnsafeFrom<::ffi_11::c_int> for StructWithAnnotatedUnsafeConstructors {
    #[inline(always)]
    unsafe fn unsafe_from(args: ::ffi_11::c_int) -> Self {
        let mut i = args;
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN37StructWithAnnotatedUnsafeConstructorsC1Ei(
                &raw mut tmp as *mut _,
                i,
            );
            tmp.assume_init()
        }
    }
}
impl ::ctor::UnsafeCtorNew<::ffi_11::c_int> for StructWithAnnotatedUnsafeConstructors {
    type CtorType = Self;
    type Error = ::ctor::Infallible;
    #[inline(always)]
    unsafe fn ctor_new(args: ::ffi_11::c_int) -> Self::CtorType {
        unsafe { <Self as ::ctor::UnsafeFrom<::ffi_11::c_int>>::unsafe_from(args) }
    }
}

/// # Safety
///
/// The C++ function is explicitly annotated as unsafe. Ensure that its safety requirements are upheld.
impl ::ctor::UnsafeFrom<(::ffi_11::c_int, ::ffi_11::c_int)>
    for StructWithAnnotatedUnsafeConstructors
{
    #[inline(always)]
    unsafe fn unsafe_from(args: (::ffi_11::c_int, ::ffi_11::c_int)) -> Self {
        let (mut i, mut j) = args;
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN37StructWithAnnotatedUnsafeConstructorsC1Eii(
                &raw mut tmp as *mut _,
                i,
                j,
            );
            tmp.assume_init()
        }
    }
}
impl ::ctor::UnsafeCtorNew<(::ffi_11::c_int, ::ffi_11::c_int)>
    for StructWithAnnotatedUnsafeConstructors
{
    type CtorType = Self;
    type Error = ::ctor::Infallible;
    #[inline(always)]
    unsafe fn ctor_new(args: (::ffi_11::c_int, ::ffi_11::c_int)) -> Self::CtorType {
        unsafe {
            <Self as ::ctor::UnsafeFrom<(::ffi_11::c_int, ::ffi_11::c_int)>>::unsafe_from(args)
        }
    }
}

/// # Safety
///
/// The C++ function is explicitly annotated as unsafe. Ensure that its safety requirements are upheld.
///
/// The caller must ensure that the following unsafe arguments are not misused by the function:
/// * `p`: raw pointer
impl ::ctor::UnsafeFrom<*mut ::ffi_11::c_int> for StructWithAnnotatedUnsafeConstructors {
    #[inline(always)]
    unsafe fn unsafe_from(args: *mut ::ffi_11::c_int) -> Self {
        let mut p = args;
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN37StructWithAnnotatedUnsafeConstructorsC1EPi(
                &raw mut tmp as *mut _,
                p,
            );
            tmp.assume_init()
        }
    }
}
impl ::ctor::UnsafeCtorNew<*mut ::ffi_11::c_int> for StructWithAnnotatedUnsafeConstructors {
    type CtorType = Self;
    type Error = ::ctor::Infallible;
    #[inline(always)]
    unsafe fn ctor_new(args: *mut ::ffi_11::c_int) -> Self::CtorType {
        unsafe { <Self as ::ctor::UnsafeFrom<*mut ::ffi_11::c_int>>::unsafe_from(args) }
    }
}

impl From<*const ::ffi_11::c_int> for StructWithAnnotatedUnsafeConstructors {
    #[inline(always)]
    fn from(args: *const ::ffi_11::c_int) -> Self {
        let mut p = args;
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN37StructWithAnnotatedUnsafeConstructorsC1EPKi(
                &raw mut tmp as *mut _,
                p,
            );
            tmp.assume_init()
        }
    }
}
impl ::ctor::CtorNew<*const ::ffi_11::c_int> for StructWithAnnotatedUnsafeConstructors {
    type CtorType = Self;
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: *const ::ffi_11::c_int) -> Self::CtorType {
        <Self as From<*const ::ffi_11::c_int>>::from(args)
    }
}

#[cfi_encoding = "48CopyCtorHasUnevaluatableExprInUnevaluatedContext"]
#[repr(C, align(8))]
#[cfg_attr(
    not(doc),
    doc = "CRUBIT_ANNOTATE: cpp_type=CopyCtorHasUnevaluatableExprInUnevaluatedContext"
)]
pub struct CopyCtorHasUnevaluatableExprInUnevaluatedContext {
    __non_field_data: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 0],
    /// Reason for representing this field as a blob of bytes:
    /// Types of non-public C++ fields can be elided away
    pub(crate) int_ptr: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 8],
}
/// Cannot infer `Send` because:
/// * field `int_ptr` is represented as opaque bytes
impl !Send for CopyCtorHasUnevaluatableExprInUnevaluatedContext {}
/// Cannot infer `Sync` because:
/// * field `int_ptr` is represented as opaque bytes
impl !Sync for CopyCtorHasUnevaluatableExprInUnevaluatedContext {}
unsafe impl ::cxx::ExternType for CopyCtorHasUnevaluatableExprInUnevaluatedContext {
    type Id = ::cxx::type_id!("CopyCtorHasUnevaluatableExprInUnevaluatedContext");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("CopyCtorHasUnevaluatableExprInUnevaluatedContext"),
    crate::CopyCtorHasUnevaluatableExprInUnevaluatedContext
);

impl Drop for CopyCtorHasUnevaluatableExprInUnevaluatedContext {
    #[inline(always)]
    fn drop<'__this>(&'__this mut self) {
        unsafe {
            crate::detail::__rust_thunk___ZN48CopyCtorHasUnevaluatableExprInUnevaluatedContextD1Ev(
                self,
            )
        }
    }
}

impl Default for CopyCtorHasUnevaluatableExprInUnevaluatedContext {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN48CopyCtorHasUnevaluatableExprInUnevaluatedContextC1Ev(
                &raw mut tmp as *mut _,
            );
            tmp.assume_init()
        }
    }
}

// error: constructor `CopyCtorHasUnevaluatableExprInUnevaluatedContext::CopyCtorHasUnevaluatableExprInUnevaluatedContext` could not be bound
//   Defaulted function relies on an invalid decl: std::declval

mod detail {
    #[allow(unused_imports)]
    use super::*;
    unsafe extern "C" {
        pub(crate) unsafe fn __rust_thunk___ZN34StructWithUserProvidedConstructorsaSERKS_<
            '__param_0,
            '__this,
        >(
            __this: &'__this mut crate::StructWithUserProvidedConstructors,
            __param_0: &'__param_0 crate::StructWithUserProvidedConstructors,
        ) -> &'__this mut crate::StructWithUserProvidedConstructors;
        #[link_name = "_ZN34StructWithUserProvidedConstructorsC1Ev"]
        pub(crate) unsafe fn __rust_thunk___ZN34StructWithUserProvidedConstructorsC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
        #[link_name = "_ZN34StructWithUserProvidedConstructorsC1ERKS_"]
        pub(crate) unsafe fn __rust_thunk___ZN34StructWithUserProvidedConstructorsC1ERKS_<
            '__param_0,
        >(
            __this: *mut ::core::ffi::c_void,
            __param_0: &'__param_0 crate::StructWithUserProvidedConstructors,
        );
        pub(crate) unsafe fn __rust_thunk___ZN39StructWithExplicitConversionConstructorC1Ei(
            __this: *mut ::core::ffi::c_void,
            i: ::ffi_11::c_int,
        );
        pub(crate) unsafe fn __rust_thunk___ZN30StructWithMultipleConstructorsC1Ei(
            __this: *mut ::core::ffi::c_void,
            i: ::ffi_11::c_int,
        );
        pub(crate) unsafe fn __rust_thunk___ZN30StructWithMultipleConstructorsC1Eii(
            __this: *mut ::core::ffi::c_void,
            i: ::ffi_11::c_int,
            j: ::ffi_11::c_int,
        );
        pub(crate) unsafe fn __rust_thunk___ZN30StructWithMultipleConstructorsC1Eiii(
            __this: *mut ::core::ffi::c_void,
            i: ::ffi_11::c_int,
            j: ::ffi_11::c_int,
            k: ::ffi_11::c_int,
        );
        pub(crate) unsafe fn __rust_thunk___ZN39StructWithImplicitConversionConstructorC1Ei(
            __this: *mut ::core::ffi::c_void,
            i: ::ffi_11::c_int,
        );
        pub(crate) unsafe fn __rust_thunk___ZN17OtherSimpleStructC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
        pub(crate) unsafe fn __rust_thunk___ZN41StructWithImplicitConversionFromReferenceC1ERK17OtherSimpleStruct<
            'other,
        >(
            __this: *mut ::core::ffi::c_void,
            other: &'other crate::OtherSimpleStruct,
        );
        pub(crate) unsafe fn __rust_thunk___ZN28StructWithInlineConstructorsaSERKS_<
            '__param_0,
            '__this,
        >(
            __this: &'__this mut crate::StructWithInlineConstructors,
            __param_0: &'__param_0 crate::StructWithInlineConstructors,
        ) -> &'__this mut crate::StructWithInlineConstructors;
        pub(crate) unsafe fn __rust_thunk___ZN28StructWithInlineConstructorsC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
        pub(crate) unsafe fn __rust_thunk___ZN28StructWithInlineConstructorsC1ERKS_<'other>(
            __this: *mut ::core::ffi::c_void,
            other: &'other crate::StructWithInlineConstructors,
        );
        pub(crate) unsafe fn __rust_thunk___ZN28StructWithInlineConstructorsC1Ei(
            __this: *mut ::core::ffi::c_void,
            i: ::ffi_11::c_int,
        );
        pub(crate) unsafe fn __rust_thunk___ZN29StructWithDeletedConstructorsaSERKS_<
            '__param_0,
            '__this,
        >(
            __this: ::core::pin::Pin<&'__this mut crate::StructWithDeletedConstructors>,
            __param_0: &'__param_0 crate::StructWithDeletedConstructors,
        ) -> ::core::pin::Pin<&'__this mut crate::StructWithDeletedConstructors>;
        pub(crate) unsafe fn __rust_thunk___ZN29StructWithPrivateConstructorsaSERKS_<
            '__param_0,
            '__this,
        >(
            __this: ::core::pin::Pin<&'__this mut crate::StructWithPrivateConstructors>,
            __param_0: &'__param_0 crate::StructWithPrivateConstructors,
        ) -> ::core::pin::Pin<&'__this mut crate::StructWithPrivateConstructors>;
        pub(crate) unsafe fn __rust_thunk___ZN41StructWithExplicitlyDefaultedConstructorsC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
        pub(crate) unsafe fn __rust_thunk___ZN32NonTrivialStructWithConstructorsC1ERKS_<
            '__param_0,
        >(
            __this: *mut ::core::ffi::c_void,
            __param_0: &'__param_0 crate::NonTrivialStructWithConstructors,
        );
        pub(crate) unsafe fn __rust_thunk___ZN32NonTrivialStructWithConstructorsaSERKS_<
            '__param_0,
            '__this,
        >(
            __this: ::core::pin::Pin<&'__this mut crate::NonTrivialStructWithConstructors>,
            __param_0: &'__param_0 crate::NonTrivialStructWithConstructors,
        ) -> ::core::pin::Pin<&'__this mut crate::NonTrivialStructWithConstructors>;
        #[link_name = "_ZN32NonTrivialStructWithConstructorsC1Ev"]
        pub(crate) unsafe fn __rust_thunk___ZN32NonTrivialStructWithConstructorsC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
        #[link_name = "_ZN32NonTrivialStructWithConstructorsC1Ei"]
        pub(crate) unsafe fn __rust_thunk___ZN32NonTrivialStructWithConstructorsC1Ei(
            __this: *mut ::core::ffi::c_void,
            __param_0: ::ffi_11::c_int,
        );
        #[link_name = "_ZN32NonTrivialStructWithConstructorsD1Ev"]
        pub(crate) unsafe fn __rust_thunk___ZN32NonTrivialStructWithConstructorsD1Ev<'__this>(
            __this: ::core::pin::Pin<&'__this mut crate::NonTrivialStructWithConstructors>,
        );
        pub(crate) unsafe fn __rust_thunk___ZN27StructWithUnsafeConstructorC1EPi(
            __this: *mut ::core::ffi::c_void,
            p: *mut ::ffi_11::c_int,
        );
        pub(crate) unsafe fn __rust_thunk___ZN47NonTrivialStructWithAnnotatedUnsafeConstructorsC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
        pub(crate) unsafe fn __rust_thunk___ZN47NonTrivialStructWithAnnotatedUnsafeConstructorsC1Ei(
            __this: *mut ::core::ffi::c_void,
            i: ::ffi_11::c_int,
        );
        pub(crate) unsafe fn __rust_thunk___ZN47NonTrivialStructWithAnnotatedUnsafeConstructorsC1Eii(
            __this: *mut ::core::ffi::c_void,
            i: ::ffi_11::c_int,
            j: ::ffi_11::c_int,
        );
        pub(crate) unsafe fn __rust_thunk___ZN47NonTrivialStructWithAnnotatedUnsafeConstructorsC1EPKi(
            __this: *mut ::core::ffi::c_void,
            p: *const ::ffi_11::c_int,
        );
        pub(crate) unsafe fn __rust_thunk___ZN47NonTrivialStructWithAnnotatedUnsafeConstructorsD1Ev<
            '__this,
        >(
            __this: ::core::pin::Pin<
                &'__this mut crate::NonTrivialStructWithAnnotatedUnsafeConstructors,
            >,
        );
        pub(crate) unsafe fn __rust_thunk___ZN37StructWithAnnotatedUnsafeConstructorsC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
        pub(crate) unsafe fn __rust_thunk___ZN37StructWithAnnotatedUnsafeConstructorsC1Ei(
            __this: *mut ::core::ffi::c_void,
            i: ::ffi_11::c_int,
        );
        pub(crate) unsafe fn __rust_thunk___ZN37StructWithAnnotatedUnsafeConstructorsC1Eii(
            __this: *mut ::core::ffi::c_void,
            i: ::ffi_11::c_int,
            j: ::ffi_11::c_int,
        );
        pub(crate) unsafe fn __rust_thunk___ZN37StructWithAnnotatedUnsafeConstructorsC1EPi(
            __this: *mut ::core::ffi::c_void,
            p: *mut ::ffi_11::c_int,
        );
        pub(crate) unsafe fn __rust_thunk___ZN37StructWithAnnotatedUnsafeConstructorsC1EPKi(
            __this: *mut ::core::ffi::c_void,
            p: *const ::ffi_11::c_int,
        );
        pub(crate) unsafe fn __rust_thunk___ZN48CopyCtorHasUnevaluatableExprInUnevaluatedContextD1Ev<
            '__this,
        >(
            __this: &'__this mut crate::CopyCtorHasUnevaluatableExprInUnevaluatedContext,
        );
        pub(crate) unsafe fn __rust_thunk___ZN48CopyCtorHasUnevaluatableExprInUnevaluatedContextC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
    }
}

const _: () = {
    assert!(::core::mem::size_of::<crate::StructWithUserProvidedConstructors>() == 4);
    assert!(::core::mem::align_of::<crate::StructWithUserProvidedConstructors>() == 4);
    static_assertions::assert_not_impl_any!(crate::StructWithUserProvidedConstructors: Copy,Drop);
    assert!(::core::mem::offset_of!(crate::StructWithUserProvidedConstructors, int_field) == 0);
    assert!(::core::mem::size_of::<crate::StructWithExplicitConversionConstructor>() == 4);
    assert!(::core::mem::align_of::<crate::StructWithExplicitConversionConstructor>() == 4);
    static_assertions::assert_impl_all!(crate::StructWithExplicitConversionConstructor: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::StructWithExplicitConversionConstructor: Drop);
    assert!(
        ::core::mem::offset_of!(crate::StructWithExplicitConversionConstructor, int_field) == 0
    );
    assert!(::core::mem::size_of::<crate::StructWithMultipleConstructors>() == 4);
    assert!(::core::mem::align_of::<crate::StructWithMultipleConstructors>() == 4);
    static_assertions::assert_impl_all!(crate::StructWithMultipleConstructors: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::StructWithMultipleConstructors: Drop);
    assert!(::core::mem::offset_of!(crate::StructWithMultipleConstructors, int_field) == 0);
    assert!(::core::mem::size_of::<crate::StructWithImplicitConversionConstructor>() == 4);
    assert!(::core::mem::align_of::<crate::StructWithImplicitConversionConstructor>() == 4);
    static_assertions::assert_impl_all!(crate::StructWithImplicitConversionConstructor: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::StructWithImplicitConversionConstructor: Drop);
    assert!(
        ::core::mem::offset_of!(crate::StructWithImplicitConversionConstructor, int_field) == 0
    );
    assert!(::core::mem::size_of::<crate::OtherSimpleStruct>() == 4);
    assert!(::core::mem::align_of::<crate::OtherSimpleStruct>() == 4);
    static_assertions::assert_impl_all!(crate::OtherSimpleStruct: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::OtherSimpleStruct: Drop);
    assert!(::core::mem::offset_of!(crate::OtherSimpleStruct, int_field) == 0);
    assert!(::core::mem::size_of::<crate::StructWithImplicitConversionFromReference>() == 4);
    assert!(::core::mem::align_of::<crate::StructWithImplicitConversionFromReference>() == 4);
    static_assertions::assert_impl_all!(crate::StructWithImplicitConversionFromReference: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::StructWithImplicitConversionFromReference: Drop);
    assert!(
        ::core::mem::offset_of!(crate::StructWithImplicitConversionFromReference, int_field) == 0
    );
    assert!(::core::mem::size_of::<crate::StructWithInlineConstructors>() == 4);
    assert!(::core::mem::align_of::<crate::StructWithInlineConstructors>() == 4);
    static_assertions::assert_not_impl_any!(crate::StructWithInlineConstructors: Copy,Drop);
    assert!(::core::mem::offset_of!(crate::StructWithInlineConstructors, int_field) == 0);
    assert!(::core::mem::size_of::<crate::StructWithDeletedConstructors>() == 4);
    assert!(::core::mem::align_of::<crate::StructWithDeletedConstructors>() == 4);
    static_assertions::assert_not_impl_any!(crate::StructWithDeletedConstructors: Copy,Drop);
    assert!(::core::mem::offset_of!(crate::StructWithDeletedConstructors, int_field) == 0);
    assert!(::core::mem::size_of::<crate::StructWithPrivateConstructors>() == 4);
    assert!(::core::mem::align_of::<crate::StructWithPrivateConstructors>() == 4);
    static_assertions::assert_not_impl_any!(crate::StructWithPrivateConstructors: Copy,Drop);
    assert!(::core::mem::offset_of!(crate::StructWithPrivateConstructors, int_field) == 0);
    assert!(::core::mem::size_of::<crate::StructWithExplicitlyDefaultedConstructors>() == 8);
    assert!(::core::mem::align_of::<crate::StructWithExplicitlyDefaultedConstructors>() == 4);
    static_assertions::assert_impl_all!(crate::StructWithExplicitlyDefaultedConstructors: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::StructWithExplicitlyDefaultedConstructors: Drop);
    assert!(
        ::core::mem::offset_of!(
            crate::StructWithExplicitlyDefaultedConstructors,
            field_with_explicit_initializer
        ) == 0
    );
    assert!(
        ::core::mem::offset_of!(
            crate::StructWithExplicitlyDefaultedConstructors,
            field_with_no_initializer
        ) == 4
    );
    assert!(::core::mem::size_of::<crate::NonTrivialStructWithConstructors>() == 4);
    assert!(::core::mem::align_of::<crate::NonTrivialStructWithConstructors>() == 4);
    static_assertions::assert_impl_all!(crate::NonTrivialStructWithConstructors: Drop);
    static_assertions::assert_not_impl_any!(crate::NonTrivialStructWithConstructors: Copy);
    assert!(::core::mem::offset_of!(crate::NonTrivialStructWithConstructors, int_field) == 0);
    static_assertions::assert_impl_all!(::ffi_11::c_int: Copy);
    assert!(::core::mem::size_of::<crate::StructWithUnsafeConstructor>() == 8);
    assert!(::core::mem::align_of::<crate::StructWithUnsafeConstructor>() == 8);
    static_assertions::assert_impl_all!(crate::StructWithUnsafeConstructor: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::StructWithUnsafeConstructor: Drop);
    assert!(::core::mem::offset_of!(crate::StructWithUnsafeConstructor, ptr_field) == 0);
    assert!(::core::mem::size_of::<crate::NonTrivialStructWithAnnotatedUnsafeConstructors>() == 4);
    assert!(::core::mem::align_of::<crate::NonTrivialStructWithAnnotatedUnsafeConstructors>() == 4);
    static_assertions::assert_impl_all!(crate::NonTrivialStructWithAnnotatedUnsafeConstructors: Drop);
    static_assertions::assert_not_impl_any!(crate::NonTrivialStructWithAnnotatedUnsafeConstructors: Copy);
    assert!(
        ::core::mem::offset_of!(crate::NonTrivialStructWithAnnotatedUnsafeConstructors, int_field)
            == 0
    );
    static_assertions::assert_impl_all!(::ffi_11::c_int: Copy);
    assert!(::core::mem::size_of::<crate::StructWithAnnotatedUnsafeConstructors>() == 4);
    assert!(::core::mem::align_of::<crate::StructWithAnnotatedUnsafeConstructors>() == 4);
    static_assertions::assert_impl_all!(crate::StructWithAnnotatedUnsafeConstructors: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::StructWithAnnotatedUnsafeConstructors: Drop);
    assert!(::core::mem::offset_of!(crate::StructWithAnnotatedUnsafeConstructors, int_field) == 0);
    assert!(::core::mem::size_of::<crate::CopyCtorHasUnevaluatableExprInUnevaluatedContext>() == 8);
    assert!(
        ::core::mem::align_of::<crate::CopyCtorHasUnevaluatableExprInUnevaluatedContext>() == 8
    );
    static_assertions::assert_impl_all!(crate::CopyCtorHasUnevaluatableExprInUnevaluatedContext: Drop);
    static_assertions::assert_not_impl_any!(crate::CopyCtorHasUnevaluatableExprInUnevaluatedContext: Copy);
    assert!(
        ::core::mem::offset_of!(crate::CopyCtorHasUnevaluatableExprInUnevaluatedContext, int_ptr)
            == 0
    );
};
