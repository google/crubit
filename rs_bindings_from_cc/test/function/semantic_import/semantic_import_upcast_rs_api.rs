// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated Rust bindings for the following C++ target:
// //rs_bindings_from_cc/test/function/semantic_import:semantic_import_upcast

#![rustfmt::skip]
#![feature(cfi_encoding, custom_inner_attributes, impl_trait_in_assoc_type, negative_impls)]
#![allow(stable_features)]
#![allow(improper_ctypes)]
#![allow(nonstandard_style)]
#![allow(unused)]
#![allow(deprecated)]
#![allow(unknown_lints, suspicious_runtime_symbol_definitions)]
#![deny(warnings)]
#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "1S"]
#[repr(C, align(4))]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=S")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct S {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
    /// Reason for representing this field as a blob of bytes:
    /// Types of non-public C++ fields can be elided away
    pub(crate) x_: [::core::mem::MaybeUninit<u8>; 4],
}
/// Cannot infer `Send` because:
/// * field `x_` is represented as opaque bytes
impl !Send for S {}
/// Cannot infer `Sync` because:
/// * field `x_` is represented as opaque bytes
impl !Sync for S {}
unsafe impl ::cxx::ExternType for S {
    type Id = ::cxx::type_id!("S");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("S"), crate::S);
impl S {
    #[inline(always)]
    pub fn x<'__this>(&'__this self) -> ::ffi_11::c_int {
        unsafe { self::s::x(self) }
    }
    #[inline(always)]
    pub fn get_x<'__this>(&'__this mut self) -> ::ffi_11::c_int {
        unsafe { self::s::get_x(self) }
    }
    #[inline(always)]
    pub fn set_x<'__this>(&'__this mut self, x: ::ffi_11::c_int) {
        unsafe { self::s::set_x(self, x) }
    }
}

impl From<::ffi_11::c_int> for S {
    #[inline(always)]
    fn from(args: ::ffi_11::c_int) -> Self {
        let mut x = args;
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN1SC1Ei(&raw mut tmp as *mut _, x);
            tmp.assume_init()
        }
    }
}
impl ::ctor::CtorNew<::ffi_11::c_int> for S {
    type CtorType = Self;
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: ::ffi_11::c_int) -> Self::CtorType {
        <Self as From<::ffi_11::c_int>>::from(args)
    }
}

pub mod s {
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn x<'__this>(__this: &'__this crate::S) -> ::ffi_11::c_int {
        unsafe { (&raw const *__this).cast::<::ffi_11::c_int>().read() }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn get_x<'__this>(__this: &'__this mut crate::S) -> ::ffi_11::c_int {
        unsafe { (&raw const *__this).cast::<::ffi_11::c_int>().read() }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn set_x<'__this>(__this: &'__this mut crate::S, x: ::ffi_11::c_int) {
        unsafe { (&raw mut *__this).cast::<::ffi_11::c_int>().write(x) }
    }
}

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "1T"]
#[repr(C, align(4))]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=T")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct T {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 4],
    /// Reason for representing this field as a blob of bytes:
    /// Types of non-public C++ fields can be elided away
    pub(crate) y_: [::core::mem::MaybeUninit<u8>; 4],
}
/// Cannot infer `Send` because:
/// * base class subobjects are not represented as Rust fields
/// * field `y_` is represented as opaque bytes
impl !Send for T {}
/// Cannot infer `Sync` because:
/// * base class subobjects are not represented as Rust fields
/// * field `y_` is represented as opaque bytes
impl !Sync for T {}
unsafe impl ::cxx::ExternType for T {
    type Id = ::cxx::type_id!("T");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("T"), crate::T);
impl T {
    #[inline(always)]
    pub fn y<'__this>(&'__this self) -> f32 {
        unsafe { self::t::y(self) }
    }
    #[inline(always)]
    pub fn get_x<'__this>(&'__this mut self) -> ::ffi_11::c_int {
        unsafe { self::t::get_x(unsafe { &mut *oops::RawUpcast::<_>::raw_upcast(self as *mut _) }) }
    }
    #[inline(always)]
    pub fn set_x<'__this>(&'__this mut self, x: ::ffi_11::c_int) {
        unsafe {
            self::t::set_x(unsafe { &mut *oops::RawUpcast::<_>::raw_upcast(self as *mut _) }, x)
        }
    }
    #[inline(always)]
    pub fn x<'__this>(&'__this self) -> ::ffi_11::c_int {
        unsafe { self::t::x(oops::Upcast::<_>::upcast(self)) }
    }
}

impl From<(::ffi_11::c_int, f32)> for T {
    #[inline(always)]
    fn from(args: (::ffi_11::c_int, f32)) -> Self {
        let (mut x, mut y) = args;
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN1TC1Eif(&raw mut tmp as *mut _, x, y);
            tmp.assume_init()
        }
    }
}
impl ::ctor::CtorNew<(::ffi_11::c_int, f32)> for T {
    type CtorType = Self;
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: (::ffi_11::c_int, f32)) -> Self::CtorType {
        <Self as From<(::ffi_11::c_int, f32)>>::from(args)
    }
}

unsafe impl oops::Inherits<crate::S> for crate::T {
    unsafe fn upcast_ptr(derived: *const Self) -> *const crate::S {
        unsafe { (derived as *const _ as *const u8).offset(0) as *const crate::S }
    }
}

pub mod t {
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn y<'__this>(__this: &'__this crate::T) -> f32 {
        unsafe { (&raw const *__this).byte_add(4).cast::<f32>().read() }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn get_x<'__this>(__this: &'__this mut crate::S) -> ::ffi_11::c_int {
        unsafe { (&raw const *__this).cast::<::ffi_11::c_int>().read() }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn set_x<'__this>(__this: &'__this mut crate::S, x: ::ffi_11::c_int) {
        unsafe { (&raw mut *__this).cast::<::ffi_11::c_int>().write(x) }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn x<'__this>(__this: &'__this crate::S) -> ::ffi_11::c_int {
        unsafe { (&raw const *__this).cast::<::ffi_11::c_int>().read() }
    }
}

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "5Chars"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=Chars")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct Chars {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
    /// Reason for representing this field as a blob of bytes:
    /// Types of non-public C++ fields can be elided away
    pub(crate) c_: [::core::mem::MaybeUninit<u8>; 1],
    /// Reason for representing this field as a blob of bytes:
    /// Types of non-public C++ fields can be elided away
    pub(crate) sc_: [::core::mem::MaybeUninit<u8>; 1],
    /// Reason for representing this field as a blob of bytes:
    /// Types of non-public C++ fields can be elided away
    pub(crate) uc_: [::core::mem::MaybeUninit<u8>; 1],
}
/// Cannot infer `Send` because:
/// * fields `c_`, `sc_`, `uc_` are represented as opaque bytes
impl !Send for Chars {}
/// Cannot infer `Sync` because:
/// * fields `c_`, `sc_`, `uc_` are represented as opaque bytes
impl !Sync for Chars {}
unsafe impl ::cxx::ExternType for Chars {
    type Id = ::cxx::type_id!("Chars");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("Chars"), crate::Chars);
impl Chars {
    #[inline(always)]
    pub fn c<'__this>(&'__this mut self) -> ::ffi_11::c_char {
        unsafe { self::chars::c(self) }
    }
    #[inline(always)]
    pub fn sc<'__this>(&'__this mut self) -> ::ffi_11::c_schar {
        unsafe { self::chars::sc(self) }
    }
    #[inline(always)]
    pub fn uc<'__this>(&'__this mut self) -> ::ffi_11::c_uchar {
        unsafe { self::chars::uc(self) }
    }
    #[inline(always)]
    pub fn set_c<'__this>(&'__this mut self, c: ::ffi_11::c_char) {
        unsafe { self::chars::set_c(self, c) }
    }
    #[inline(always)]
    pub fn set_sc<'__this>(&'__this mut self, sc: ::ffi_11::c_schar) {
        unsafe { self::chars::set_sc(self, sc) }
    }
    #[inline(always)]
    pub fn set_uc<'__this>(&'__this mut self, uc: ::ffi_11::c_uchar) {
        unsafe { self::chars::set_uc(self, uc) }
    }
}

impl Default for Chars {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN5CharsC1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

pub mod chars {
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn c<'__this>(__this: &'__this mut crate::Chars) -> ::ffi_11::c_char {
        unsafe { (&raw const *__this).cast::<::ffi_11::c_char>().read() }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn sc<'__this>(__this: &'__this mut crate::Chars) -> ::ffi_11::c_schar {
        unsafe { (&raw const *__this).byte_add(1).cast::<::ffi_11::c_schar>().read() }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn uc<'__this>(__this: &'__this mut crate::Chars) -> ::ffi_11::c_uchar {
        unsafe { (&raw const *__this).byte_add(2).cast::<::ffi_11::c_uchar>().read() }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn set_c<'__this>(__this: &'__this mut crate::Chars, c: ::ffi_11::c_char) {
        unsafe { (&raw mut *__this).cast::<::ffi_11::c_char>().write(c) }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn set_sc<'__this>(__this: &'__this mut crate::Chars, sc: ::ffi_11::c_schar) {
        unsafe { (&raw mut *__this).byte_add(1).cast::<::ffi_11::c_schar>().write(sc) }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn set_uc<'__this>(__this: &'__this mut crate::Chars, uc: ::ffi_11::c_uchar) {
        unsafe { (&raw mut *__this).byte_add(2).cast::<::ffi_11::c_uchar>().write(uc) }
    }
}

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "5Bools"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=Bools")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct Bools {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
    /// Reason for representing this field as a blob of bytes:
    /// Types of non-public C++ fields can be elided away
    pub(crate) b_: [::core::mem::MaybeUninit<u8>; 1],
}
/// Cannot infer `Send` because:
/// * field `b_` is represented as opaque bytes
impl !Send for Bools {}
/// Cannot infer `Sync` because:
/// * field `b_` is represented as opaque bytes
impl !Sync for Bools {}
unsafe impl ::cxx::ExternType for Bools {
    type Id = ::cxx::type_id!("Bools");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("Bools"), crate::Bools);
impl Bools {
    #[inline(always)]
    pub fn b<'__this>(&'__this mut self) -> bool {
        unsafe { self::bools::b(self) }
    }
    #[inline(always)]
    pub fn set_b<'__this>(&'__this mut self, b: bool) {
        unsafe { self::bools::set_b(self, b) }
    }
}

impl Default for Bools {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN5BoolsC1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

pub mod bools {
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn b<'__this>(__this: &'__this mut crate::Bools) -> bool {
        unsafe { (&raw const *__this).cast::<bool>().read() }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn set_b<'__this>(__this: &'__this mut crate::Bools, b: bool) {
        unsafe { (&raw mut *__this).cast::<bool>().write(b) }
    }
}

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "8Pointers"]
#[repr(C, align(8))]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=Pointers")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct Pointers {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
    /// Reason for representing this field as a blob of bytes:
    /// Types of non-public C++ fields can be elided away
    pub(crate) p_: [::core::mem::MaybeUninit<u8>; 8],
    /// Reason for representing this field as a blob of bytes:
    /// Types of non-public C++ fields can be elided away
    pub(crate) mut_p_: [::core::mem::MaybeUninit<u8>; 8],
}
/// Cannot infer `Send` because:
/// * fields `p_`, `mut_p_` are represented as opaque bytes
impl !Send for Pointers {}
/// Cannot infer `Sync` because:
/// * fields `p_`, `mut_p_` are represented as opaque bytes
impl !Sync for Pointers {}
unsafe impl ::cxx::ExternType for Pointers {
    type Id = ::cxx::type_id!("Pointers");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("Pointers"), crate::Pointers);
impl Pointers {
    #[inline(always)]
    pub fn p<'__this>(&'__this self) -> *const ::ffi_11::c_int {
        unsafe { self::pointers::p(self) }
    }
    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `p`: raw pointer
    #[inline(always)]
    pub unsafe fn set_p<'__this>(&'__this mut self, p: *const ::ffi_11::c_int) {
        unsafe { self::pointers::set_p(self, p) }
    }
    #[inline(always)]
    pub fn mut_p<'__this>(&'__this self) -> *mut ::ffi_11::c_int {
        unsafe { self::pointers::mut_p(self) }
    }
    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `mut_p`: raw pointer
    #[inline(always)]
    pub unsafe fn set_mut_p<'__this>(&'__this mut self, mut_p: *mut ::ffi_11::c_int) {
        unsafe { self::pointers::set_mut_p(self, mut_p) }
    }
}

impl Default for Pointers {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN8PointersC1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

pub mod pointers {
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn p<'__this>(__this: &'__this crate::Pointers) -> *const ::ffi_11::c_int {
        unsafe { (&raw const *__this).cast::<*const ::ffi_11::c_int>().read() }
    }
    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `p`: raw pointer
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub unsafe fn set_p<'__this>(__this: &'__this mut crate::Pointers, p: *const ::ffi_11::c_int) {
        unsafe { (&raw mut *__this).cast::<*const ::ffi_11::c_int>().write(p) }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn mut_p<'__this>(__this: &'__this crate::Pointers) -> *mut ::ffi_11::c_int {
        unsafe { (&raw const *__this).byte_add(8).cast::<*mut ::ffi_11::c_int>().read() }
    }
    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `mut_p`: raw pointer
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub unsafe fn set_mut_p<'__this>(
        __this: &'__this mut crate::Pointers,
        mut_p: *mut ::ffi_11::c_int,
    ) {
        unsafe { (&raw mut *__this).byte_add(8).cast::<*mut ::ffi_11::c_int>().write(mut_p) }
    }
}

/// Not Rust-movable: destructor is user-provided; annotate the type with CRUBIT_UNSAFE_BITWISE_RELOCATABLE if a memcpy move is sound
#[::ctor::recursively_pinned(PinnedDrop)]
#[cfi_encoding = "10NonTrivial"]
#[repr(C, align(8))]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=NonTrivial")]
pub struct NonTrivial {
    __non_field_data: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 0],
    /// Reason for representing this field as a blob of bytes:
    /// Types of non-public C++ fields can be elided away
    pub(crate) p_: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 8],
    /// Reason for representing this field as a blob of bytes:
    /// Types of non-public C++ fields can be elided away
    pub(crate) mut_p_: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 8],
}
/// Cannot infer `Send` because:
/// * fields `p_`, `mut_p_` are represented as opaque bytes
impl !Send for NonTrivial {}
/// Cannot infer `Sync` because:
/// * fields `p_`, `mut_p_` are represented as opaque bytes
impl !Sync for NonTrivial {}
unsafe impl ::cxx::ExternType for NonTrivial {
    type Id = ::cxx::type_id!("NonTrivial");
    type Kind = ::cxx::kind::Opaque;
}
forward_declare::unsafe_define!(forward_declare::symbol!("NonTrivial"), crate::NonTrivial);
impl NonTrivial {
    #[inline(always)]
    pub fn p<'__this>(&'__this self) -> *const crate::NonTrivial {
        unsafe { self::non_trivial::p(self) }
    }
    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `p`: raw pointer
    #[inline(always)]
    pub unsafe fn set_p<'__this>(self: ::core::pin::Pin<&'__this mut Self>, p: *const Self) {
        unsafe { self::non_trivial::set_p(self, p) }
    }
    #[inline(always)]
    pub fn mut_p<'__this>(self: ::core::pin::Pin<&'__this mut Self>) -> *mut crate::NonTrivial {
        unsafe { self::non_trivial::mut_p(self) }
    }
    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `mut_p`: raw pointer
    #[inline(always)]
    pub unsafe fn set_mut_p<'__this>(self: ::core::pin::Pin<&'__this mut Self>, mut_p: *mut Self) {
        unsafe { self::non_trivial::set_mut_p(self, mut_p) }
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

/// A user-provided destructor is what makes this type non-trivial (and so
/// `!Unpin` in Rust).
/// `= default` would defeat the purpose.
impl ::ctor::PinnedDrop for NonTrivial {
    #[inline(always)]
    unsafe fn pinned_drop<'__this>(self: ::core::pin::Pin<&'__this mut Self>) {
        unsafe { crate::detail::__rust_thunk___ZN10NonTrivialD1Ev(self) }
    }
}

pub mod non_trivial {
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn p<'__this>(__this: &'__this crate::NonTrivial) -> *const crate::NonTrivial {
        unsafe { (&raw const *__this).cast::<*const crate::NonTrivial>().read() }
    }
    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `p`: raw pointer
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub unsafe fn set_p<'__this>(
        __this: ::core::pin::Pin<&'__this mut crate::NonTrivial>,
        p: *const crate::NonTrivial,
    ) {
        unsafe {
            (&raw mut *::core::pin::Pin::into_inner_unchecked(__this))
                .cast::<*const crate::NonTrivial>()
                .write(p)
        }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn mut_p<'__this>(
        __this: ::core::pin::Pin<&'__this mut crate::NonTrivial>,
    ) -> *mut crate::NonTrivial {
        unsafe { (&raw const *__this).byte_add(8).cast::<*mut crate::NonTrivial>().read() }
    }
    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `mut_p`: raw pointer
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub unsafe fn set_mut_p<'__this>(
        __this: ::core::pin::Pin<&'__this mut crate::NonTrivial>,
        mut_p: *mut crate::NonTrivial,
    ) {
        unsafe {
            (&raw mut *::core::pin::Pin::into_inner_unchecked(__this))
                .byte_add(8)
                .cast::<*mut crate::NonTrivial>()
                .write(mut_p)
        }
    }
}

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "7Padding"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=Padding")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct Padding {
    pub pad_: ::ffi_11::c_long,
}
unsafe impl ::cxx::ExternType for Padding {
    type Id = ::cxx::type_id!("Padding");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("Padding"), crate::Padding);

impl Default for Padding {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN7PaddingC1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "11PointerBase"]
#[repr(C, align(8))]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=PointerBase")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct PointerBase {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
    /// Reason for representing this field as a blob of bytes:
    /// Types of non-public C++ fields can be elided away
    pub(crate) base_p_: [::core::mem::MaybeUninit<u8>; 8],
}
/// Cannot infer `Send` because:
/// * field `base_p_` is represented as opaque bytes
impl !Send for PointerBase {}
/// Cannot infer `Sync` because:
/// * field `base_p_` is represented as opaque bytes
impl !Sync for PointerBase {}
unsafe impl ::cxx::ExternType for PointerBase {
    type Id = ::cxx::type_id!("PointerBase");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("PointerBase"), crate::PointerBase);
impl PointerBase {
    #[inline(always)]
    pub fn base_p<'__this>(&'__this self) -> *const ::ffi_11::c_int {
        unsafe { self::pointer_base::base_p(self) }
    }
    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `base_p`: raw pointer
    #[inline(always)]
    pub unsafe fn set_base_p<'__this>(&'__this mut self, base_p: *const ::ffi_11::c_int) {
        unsafe { self::pointer_base::set_base_p(self, base_p) }
    }
}

impl Default for PointerBase {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN11PointerBaseC1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

pub mod pointer_base {
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn base_p<'__this>(__this: &'__this crate::PointerBase) -> *const ::ffi_11::c_int {
        unsafe { (&raw const *__this).cast::<*const ::ffi_11::c_int>().read() }
    }
    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `base_p`: raw pointer
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub unsafe fn set_base_p<'__this>(
        __this: &'__this mut crate::PointerBase,
        base_p: *const ::ffi_11::c_int,
    ) {
        unsafe { (&raw mut *__this).cast::<*const ::ffi_11::c_int>().write(base_p) }
    }
}

/// `PointerBase` is at a non-zero offset within `DerivedPointers`, so the
/// accessors declared here must not reuse `PointerBase`'s offset for `base_p_`.
/// They therefore keep using a thunk, unlike `PointerBase`'s own accessors.
#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "15DerivedPointers"]
#[repr(C, align(8))]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=DerivedPointers")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct DerivedPointers {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 16],
}
/// Cannot infer `Send` because:
/// * base class subobjects are not represented as Rust fields
impl !Send for DerivedPointers {}
/// Cannot infer `Sync` because:
/// * base class subobjects are not represented as Rust fields
impl !Sync for DerivedPointers {}
unsafe impl ::cxx::ExternType for DerivedPointers {
    type Id = ::cxx::type_id!("DerivedPointers");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("DerivedPointers"),
    crate::DerivedPointers
);
impl DerivedPointers {
    #[inline(always)]
    pub fn p<'__this>(&'__this self) -> *const ::ffi_11::c_int {
        unsafe { self::derived_pointers::p(self) }
    }
    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `p`: raw pointer
    #[inline(always)]
    pub unsafe fn set_p<'__this>(&'__this mut self, p: *const ::ffi_11::c_int) {
        unsafe { self::derived_pointers::set_p(self, p) }
    }
    #[inline(always)]
    pub fn base_p<'__this>(&'__this self) -> *const ::ffi_11::c_int {
        unsafe { self::derived_pointers::base_p(oops::Upcast::<_>::upcast(self)) }
    }
    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `base_p`: raw pointer
    #[inline(always)]
    pub unsafe fn set_base_p<'__this>(&'__this mut self, base_p: *const ::ffi_11::c_int) {
        unsafe {
            self::derived_pointers::set_base_p(
                unsafe { &mut *oops::RawUpcast::<_>::raw_upcast(self as *mut _) },
                base_p,
            )
        }
    }
}

impl Default for DerivedPointers {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN15DerivedPointersC1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

unsafe impl oops::Inherits<crate::Padding> for crate::DerivedPointers {
    unsafe fn upcast_ptr(derived: *const Self) -> *const crate::Padding {
        unsafe { (derived as *const _ as *const u8).offset(0) as *const crate::Padding }
    }
}

unsafe impl oops::Inherits<crate::PointerBase> for crate::DerivedPointers {
    unsafe fn upcast_ptr(derived: *const Self) -> *const crate::PointerBase {
        unsafe { (derived as *const _ as *const u8).offset(8) as *const crate::PointerBase }
    }
}

pub mod derived_pointers {
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn p<'__this>(__this: &'__this crate::DerivedPointers) -> *const ::ffi_11::c_int {
        unsafe { crate::detail::__rust_thunk___ZNK15DerivedPointers1pEv(__this) }
    }
    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `p`: raw pointer
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub unsafe fn set_p<'__this>(
        __this: &'__this mut crate::DerivedPointers,
        p: *const ::ffi_11::c_int,
    ) {
        unsafe { crate::detail::__rust_thunk___ZN15DerivedPointers5set_pEPKi(__this, p) }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn base_p<'__this>(__this: &'__this crate::PointerBase) -> *const ::ffi_11::c_int {
        unsafe { (&raw const *__this).cast::<*const ::ffi_11::c_int>().read() }
    }
    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `base_p`: raw pointer
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub unsafe fn set_base_p<'__this>(
        __this: &'__this mut crate::PointerBase,
        base_p: *const ::ffi_11::c_int,
    ) {
        unsafe { (&raw mut *__this).cast::<*const ::ffi_11::c_int>().write(base_p) }
    }
}

forward_declare::forward_declare!(pub Incomplete = forward_declare::symbol!("Incomplete"));

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "12MorePointers"]
#[repr(C, align(8))]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=MorePointers")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct MorePointers {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
    /// Reason for representing this field as a blob of bytes:
    /// Types of non-public C++ fields can be elided away
    pub(crate) v_: [::core::mem::MaybeUninit<u8>; 8],
    /// Reason for representing this field as a blob of bytes:
    /// Types of non-public C++ fields can be elided away
    pub(crate) i_: [::core::mem::MaybeUninit<u8>; 8],
}
/// Cannot infer `Send` because:
/// * fields `v_`, `i_` are represented as opaque bytes
impl !Send for MorePointers {}
/// Cannot infer `Sync` because:
/// * fields `v_`, `i_` are represented as opaque bytes
impl !Sync for MorePointers {}
unsafe impl ::cxx::ExternType for MorePointers {
    type Id = ::cxx::type_id!("MorePointers");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("MorePointers"), crate::MorePointers);
impl MorePointers {
    #[inline(always)]
    pub fn v<'__this>(&'__this self) -> *mut ::ffi_11::c_void {
        unsafe { self::more_pointers::v(self) }
    }
    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `v`: raw pointer
    #[inline(always)]
    pub unsafe fn set_v<'__this>(&'__this mut self, v: *mut ::ffi_11::c_void) {
        unsafe { self::more_pointers::set_v(self, v) }
    }
    #[inline(always)]
    pub fn i<'__this>(&'__this self) -> *mut crate::Incomplete {
        unsafe { self::more_pointers::i(self) }
    }
    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `i`: raw pointer
    #[inline(always)]
    pub unsafe fn set_i<'__this>(&'__this mut self, i: *mut crate::Incomplete) {
        unsafe { self::more_pointers::set_i(self, i) }
    }
}

impl Default for MorePointers {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN12MorePointersC1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

pub mod more_pointers {
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn v<'__this>(__this: &'__this crate::MorePointers) -> *mut ::ffi_11::c_void {
        unsafe { (&raw const *__this).cast::<*mut ::ffi_11::c_void>().read() }
    }
    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `v`: raw pointer
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub unsafe fn set_v<'__this>(
        __this: &'__this mut crate::MorePointers,
        v: *mut ::ffi_11::c_void,
    ) {
        unsafe { (&raw mut *__this).cast::<*mut ::ffi_11::c_void>().write(v) }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn i<'__this>(__this: &'__this crate::MorePointers) -> *mut crate::Incomplete {
        unsafe { (&raw const *__this).byte_add(8).cast::<*mut crate::Incomplete>().read() }
    }
    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `i`: raw pointer
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub unsafe fn set_i<'__this>(
        __this: &'__this mut crate::MorePointers,
        i: *mut crate::Incomplete,
    ) {
        unsafe { (&raw mut *__this).byte_add(8).cast::<*mut crate::Incomplete>().write(i) }
    }
}

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "29StructWithRecordAndFreeGetter"]
#[repr(C, align(4))]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=StructWithRecordAndFreeGetter")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct StructWithRecordAndFreeGetter {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
    /// Reason for representing this field as a blob of bytes:
    /// Types of non-public C++ fields can be elided away
    pub(crate) s_: [::core::mem::MaybeUninit<u8>; 4],
}
/// Cannot infer `Send` because:
/// * field `s_` is represented as opaque bytes
impl !Send for StructWithRecordAndFreeGetter {}
/// Cannot infer `Sync` because:
/// * field `s_` is represented as opaque bytes
impl !Sync for StructWithRecordAndFreeGetter {}
unsafe impl ::cxx::ExternType for StructWithRecordAndFreeGetter {
    type Id = ::cxx::type_id!("StructWithRecordAndFreeGetter");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("StructWithRecordAndFreeGetter"),
    crate::StructWithRecordAndFreeGetter
);
impl StructWithRecordAndFreeGetter {
    #[inline(always)]
    pub fn s<'__this>(&'__this self) -> crate::S {
        unsafe { self::struct_with_record_and_free_getter::s(self) }
    }
}

impl From<::ffi_11::c_int> for StructWithRecordAndFreeGetter {
    #[inline(always)]
    fn from(args: ::ffi_11::c_int) -> Self {
        let mut x = args;
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN29StructWithRecordAndFreeGetterC1Ei(
                &raw mut tmp as *mut _,
                x,
            );
            tmp.assume_init()
        }
    }
}
impl ::ctor::CtorNew<::ffi_11::c_int> for StructWithRecordAndFreeGetter {
    type CtorType = Self;
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: ::ffi_11::c_int) -> Self::CtorType {
        <Self as From<::ffi_11::c_int>>::from(args)
    }
}

#[inline(always)]
pub fn free_get_s<'__param_0>(
    __param_0: &'__param_0 crate::StructWithRecordAndFreeGetter,
) -> crate::S {
    unsafe { (&raw const *__param_0).cast::<crate::S>().read() }
}

pub mod struct_with_record_and_free_getter {
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn s<'__this>(__this: &'__this crate::StructWithRecordAndFreeGetter) -> crate::S {
        unsafe { (&raw const *__this).cast::<crate::S>().read() }
    }
}

/// The trivial default constructor of this struct is implemented by zero-filling
/// it, without a C++ thunk.
///
/// # Safety
///
/// To call a function that accepts this type, you must uphold these requirements:
/// * Document why the following public unsafe fields of this type cannot be misused by callee:
///   * `p`: raw pointer
#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "14TrivialDefault"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=TrivialDefault")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct TrivialDefault {
    pub a: ::ffi_11::c_int,
    pub p: *const ::ffi_11::c_int,
}
unsafe impl ::cxx::ExternType for TrivialDefault {
    type Id = ::cxx::type_id!("TrivialDefault");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("TrivialDefault"), crate::TrivialDefault);

impl Default for TrivialDefault {
    #[inline(always)]
    fn default() -> Self {
        unsafe { ::core::mem::MaybeUninit::<Self>::zeroed().assume_init() }
    }
}

/// Like `TrivialDefault`, but `!Unpin`.
///
/// Not Rust-movable: destructor is user-provided; annotate the type with CRUBIT_UNSAFE_BITWISE_RELOCATABLE if a memcpy move is sound
///
/// # Safety
///
/// To call a function that accepts this type, you must uphold these requirements:
/// * Document why the following public unsafe fields of this type cannot be misused by callee:
///   * `p`: raw pointer
#[::ctor::recursively_pinned(PinnedDrop)]
#[cfi_encoding = "22TrivialDefaultNotUnpin"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=TrivialDefaultNotUnpin")]
pub struct TrivialDefaultNotUnpin {
    pub a: ::ffi_11::c_int,
    pub p: *const ::ffi_11::c_int,
}
unsafe impl ::cxx::ExternType for TrivialDefaultNotUnpin {
    type Id = ::cxx::type_id!("TrivialDefaultNotUnpin");
    type Kind = ::cxx::kind::Opaque;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("TrivialDefaultNotUnpin"),
    crate::TrivialDefaultNotUnpin
);

impl ::ctor::CtorNew<()> for TrivialDefaultNotUnpin {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: ()) -> Self::CtorType {
        let () = args;
        unsafe {
            ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                __crubit_dest.write_bytes(0, 1);
            })
        }
    }
}

impl<'__param_0> ::ctor::CtorNew<&'__param_0 Self> for TrivialDefaultNotUnpin {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: &'__param_0 Self) -> Self::CtorType {
        unsafe {
            ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                let mut __param_0 = args;
                crate::detail::__rust_thunk___ZN22TrivialDefaultNotUnpinC1ERKS_(
                    __crubit_dest as *mut ::core::ffi::c_void,
                    __param_0,
                );
            })
        }
    }
}
impl<'__param_0> ::ctor::CtorNew<(&'__param_0 Self,)> for TrivialDefaultNotUnpin {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: (&'__param_0 Self,)) -> Self::CtorType {
        let (arg,) = args;
        <Self as ::ctor::CtorNew<&'__param_0 Self>>::ctor_new(arg)
    }
}

impl<'__param_0> ::ctor::Assign<&'__param_0 Self> for TrivialDefaultNotUnpin {
    #[inline(always)]
    fn assign<'__this>(self: ::core::pin::Pin<&'__this mut Self>, __param_0: &'__param_0 Self) {
        unsafe {
            crate::detail::__rust_thunk___ZN22TrivialDefaultNotUnpinaSERKS_(self, __param_0);
        }
    }
}

impl ::ctor::PinnedDrop for TrivialDefaultNotUnpin {
    #[inline(always)]
    unsafe fn pinned_drop<'__this>(self: ::core::pin::Pin<&'__this mut Self>) {
        unsafe { crate::detail::__rust_thunk___ZN22TrivialDefaultNotUnpinD1Ev(self) }
    }
}

#[repr(transparent)]
#[derive(Debug, PartialEq, Eq, Copy, Clone, Hash, PartialOrd, Ord)]
#[cfi_encoding = "5Color"]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=Color")]
pub struct Color(::ffi_11::c_int);
impl Color {
    pub const kRed: Color = Color(::ffi_11::new_c_int(0));
    pub const kGreen: Color = Color(::ffi_11::new_c_int(1));
    pub const kBlue: Color = Color(::ffi_11::new_c_int(2));
    pub const fn from_raw(value: ::ffi_11::c_int) -> Self {
        Self(value)
    }
    pub const fn into_raw(self) -> ::ffi_11::c_int {
        self.0
    }
}
impl From<::ffi_11::c_int> for Color {
    fn from(value: ::ffi_11::c_int) -> Color {
        Color(value)
    }
}
impl From<Color> for ::ffi_11::c_int {
    fn from(value: Color) -> ::ffi_11::c_int {
        value.0
    }
}

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "9EnumField"]
#[repr(C, align(4))]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=EnumField")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct EnumField {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
    /// Reason for representing this field as a blob of bytes:
    /// Types of non-public C++ fields can be elided away
    pub(crate) color_: [::core::mem::MaybeUninit<u8>; 4],
}
/// Cannot infer `Send` because:
/// * field `color_` is represented as opaque bytes
impl !Send for EnumField {}
/// Cannot infer `Sync` because:
/// * field `color_` is represented as opaque bytes
impl !Sync for EnumField {}
unsafe impl ::cxx::ExternType for EnumField {
    type Id = ::cxx::type_id!("EnumField");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("EnumField"), crate::EnumField);
impl EnumField {
    #[inline(always)]
    pub fn color<'__this>(&'__this self) -> crate::Color {
        unsafe { self::enum_field::color(self) }
    }
    #[inline(always)]
    pub fn set_color<'__this>(&'__this mut self, color: crate::Color) {
        unsafe { self::enum_field::set_color(self, color) }
    }
}

impl From<crate::Color> for EnumField {
    #[inline(always)]
    fn from(args: crate::Color) -> Self {
        let mut color = args;
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN9EnumFieldC1E5Color(&raw mut tmp as *mut _, color);
            tmp.assume_init()
        }
    }
}
impl ::ctor::CtorNew<crate::Color> for EnumField {
    type CtorType = Self;
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: crate::Color) -> Self::CtorType {
        <Self as From<crate::Color>>::from(args)
    }
}

pub mod enum_field {
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn color<'__this>(__this: &'__this crate::EnumField) -> crate::Color {
        unsafe { (&raw const *__this).cast::<crate::Color>().read() }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn set_color<'__this>(__this: &'__this mut crate::EnumField, color: crate::Color) {
        unsafe { (&raw mut *__this).cast::<crate::Color>().write(color) }
    }
}

mod detail {
    #[allow(unused_imports)]
    use super::*;
    unsafe extern "C" {
        pub(crate) unsafe fn __rust_thunk___ZN1SC1Ei(
            __this: *mut ::core::ffi::c_void,
            x: ::ffi_11::c_int,
        );
        pub(crate) unsafe fn __rust_thunk___ZN1TC1Eif(
            __this: *mut ::core::ffi::c_void,
            x: ::ffi_11::c_int,
            y: f32,
        );
        pub(crate) unsafe fn __rust_thunk___ZN5CharsC1Ev(__this: *mut ::core::ffi::c_void);
        pub(crate) unsafe fn __rust_thunk___ZN5BoolsC1Ev(__this: *mut ::core::ffi::c_void);
        pub(crate) unsafe fn __rust_thunk___ZN8PointersC1Ev(__this: *mut ::core::ffi::c_void);
        pub(crate) unsafe fn __rust_thunk___ZN10NonTrivialC1ERKS_<'__param_0>(
            __this: *mut ::core::ffi::c_void,
            __param_0: &'__param_0 crate::NonTrivial,
        );
        pub(crate) unsafe fn __rust_thunk___ZN10NonTrivialaSERKS_<'__param_0, '__this>(
            __this: ::core::pin::Pin<&'__this mut crate::NonTrivial>,
            __param_0: &'__param_0 crate::NonTrivial,
        ) -> ::core::pin::Pin<&'__this mut crate::NonTrivial>;
        pub(crate) unsafe fn __rust_thunk___ZN10NonTrivialC1Ev(__this: *mut ::core::ffi::c_void);
        pub(crate) unsafe fn __rust_thunk___ZN10NonTrivialD1Ev<'__this>(
            __this: ::core::pin::Pin<&'__this mut crate::NonTrivial>,
        );
        pub(crate) unsafe fn __rust_thunk___ZN7PaddingC1Ev(__this: *mut ::core::ffi::c_void);
        pub(crate) unsafe fn __rust_thunk___ZN11PointerBaseC1Ev(__this: *mut ::core::ffi::c_void);
        pub(crate) unsafe fn __rust_thunk___ZN15DerivedPointersC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
        pub(crate) unsafe fn __rust_thunk___ZNK15DerivedPointers1pEv<'__this>(
            __this: &'__this crate::DerivedPointers,
        ) -> *const ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___ZN15DerivedPointers5set_pEPKi<'__this>(
            __this: &'__this mut crate::DerivedPointers,
            p: *const ::ffi_11::c_int,
        );
        pub(crate) unsafe fn __rust_thunk___ZN12MorePointersC1Ev(__this: *mut ::core::ffi::c_void);
        pub(crate) unsafe fn __rust_thunk___ZN29StructWithRecordAndFreeGetterC1Ei(
            __this: *mut ::core::ffi::c_void,
            x: ::ffi_11::c_int,
        );
        pub(crate) unsafe fn __rust_thunk___ZN22TrivialDefaultNotUnpinC1ERKS_<'__param_0>(
            __this: *mut ::core::ffi::c_void,
            __param_0: &'__param_0 crate::TrivialDefaultNotUnpin,
        );
        pub(crate) unsafe fn __rust_thunk___ZN22TrivialDefaultNotUnpinaSERKS_<'__param_0, '__this>(
            __this: ::core::pin::Pin<&'__this mut crate::TrivialDefaultNotUnpin>,
            __param_0: &'__param_0 crate::TrivialDefaultNotUnpin,
        ) -> ::core::pin::Pin<&'__this mut crate::TrivialDefaultNotUnpin>;
        pub(crate) unsafe fn __rust_thunk___ZN22TrivialDefaultNotUnpinD1Ev<'__this>(
            __this: ::core::pin::Pin<&'__this mut crate::TrivialDefaultNotUnpin>,
        );
        pub(crate) unsafe fn __rust_thunk___ZN9EnumFieldC1E5Color(
            __this: *mut ::core::ffi::c_void,
            color: crate::Color,
        );
    }
}

const _: () = {
    assert!(::core::mem::size_of::<crate::S>() == 4);
    assert!(::core::mem::align_of::<crate::S>() == 4);
    static_assertions::assert_impl_all!(crate::S: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::S: Drop);
    assert!(::core::mem::offset_of!(crate::S, x_) == 0);
    assert!(::core::mem::size_of::<crate::T>() == 8);
    assert!(::core::mem::align_of::<crate::T>() == 4);
    static_assertions::assert_impl_all!(crate::T: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::T: Drop);
    assert!(::core::mem::offset_of!(crate::T, y_) == 4);
    assert!(::core::mem::size_of::<crate::Chars>() == 3);
    assert!(::core::mem::align_of::<crate::Chars>() == 1);
    static_assertions::assert_impl_all!(crate::Chars: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::Chars: Drop);
    assert!(::core::mem::offset_of!(crate::Chars, c_) == 0);
    assert!(::core::mem::offset_of!(crate::Chars, sc_) == 1);
    assert!(::core::mem::offset_of!(crate::Chars, uc_) == 2);
    assert!(::core::mem::size_of::<crate::Bools>() == 1);
    assert!(::core::mem::align_of::<crate::Bools>() == 1);
    static_assertions::assert_impl_all!(crate::Bools: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::Bools: Drop);
    assert!(::core::mem::offset_of!(crate::Bools, b_) == 0);
    assert!(::core::mem::size_of::<crate::Pointers>() == 16);
    assert!(::core::mem::align_of::<crate::Pointers>() == 8);
    static_assertions::assert_impl_all!(crate::Pointers: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::Pointers: Drop);
    assert!(::core::mem::offset_of!(crate::Pointers, p_) == 0);
    assert!(::core::mem::offset_of!(crate::Pointers, mut_p_) == 8);
    assert!(::core::mem::size_of::<crate::NonTrivial>() == 16);
    assert!(::core::mem::align_of::<crate::NonTrivial>() == 8);
    static_assertions::assert_impl_all!(crate::NonTrivial: Drop);
    static_assertions::assert_not_impl_any!(crate::NonTrivial: Copy);
    assert!(::core::mem::offset_of!(crate::NonTrivial, p_) == 0);
    assert!(::core::mem::offset_of!(crate::NonTrivial, mut_p_) == 8);
    assert!(::core::mem::size_of::<crate::Padding>() == 8);
    assert!(::core::mem::align_of::<crate::Padding>() == 8);
    static_assertions::assert_impl_all!(crate::Padding: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::Padding: Drop);
    assert!(::core::mem::offset_of!(crate::Padding, pad_) == 0);
    assert!(::core::mem::size_of::<crate::PointerBase>() == 8);
    assert!(::core::mem::align_of::<crate::PointerBase>() == 8);
    static_assertions::assert_impl_all!(crate::PointerBase: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::PointerBase: Drop);
    assert!(::core::mem::offset_of!(crate::PointerBase, base_p_) == 0);
    assert!(::core::mem::size_of::<crate::DerivedPointers>() == 16);
    assert!(::core::mem::align_of::<crate::DerivedPointers>() == 8);
    static_assertions::assert_impl_all!(crate::DerivedPointers: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::DerivedPointers: Drop);

    assert!(::core::mem::size_of::<crate::MorePointers>() == 16);
    assert!(::core::mem::align_of::<crate::MorePointers>() == 8);
    static_assertions::assert_impl_all!(crate::MorePointers: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::MorePointers: Drop);
    assert!(::core::mem::offset_of!(crate::MorePointers, v_) == 0);
    assert!(::core::mem::offset_of!(crate::MorePointers, i_) == 8);
    assert!(::core::mem::size_of::<crate::StructWithRecordAndFreeGetter>() == 4);
    assert!(::core::mem::align_of::<crate::StructWithRecordAndFreeGetter>() == 4);
    static_assertions::assert_impl_all!(crate::StructWithRecordAndFreeGetter: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::StructWithRecordAndFreeGetter: Drop);
    assert!(::core::mem::offset_of!(crate::StructWithRecordAndFreeGetter, s_) == 0);
    assert!(::core::mem::size_of::<crate::TrivialDefault>() == 16);
    assert!(::core::mem::align_of::<crate::TrivialDefault>() == 8);
    static_assertions::assert_impl_all!(crate::TrivialDefault: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::TrivialDefault: Drop);
    assert!(::core::mem::offset_of!(crate::TrivialDefault, a) == 0);
    assert!(::core::mem::offset_of!(crate::TrivialDefault, p) == 8);
    assert!(::core::mem::size_of::<crate::TrivialDefaultNotUnpin>() == 16);
    assert!(::core::mem::align_of::<crate::TrivialDefaultNotUnpin>() == 8);
    static_assertions::assert_impl_all!(crate::TrivialDefaultNotUnpin: Drop);
    static_assertions::assert_not_impl_any!(crate::TrivialDefaultNotUnpin: Copy);
    assert!(::core::mem::offset_of!(crate::TrivialDefaultNotUnpin, a) == 0);
    assert!(::core::mem::offset_of!(crate::TrivialDefaultNotUnpin, p) == 8);
    static_assertions::assert_impl_all!(::ffi_11::c_int: Copy);
    static_assertions::assert_impl_all!(*const::ffi_11::c_int: Copy);
    assert!(::core::mem::size_of::<crate::EnumField>() == 4);
    assert!(::core::mem::align_of::<crate::EnumField>() == 4);
    static_assertions::assert_impl_all!(crate::EnumField: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::EnumField: Drop);
    assert!(::core::mem::offset_of!(crate::EnumField, color_) == 0);
};
