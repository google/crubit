// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated Rust bindings for the following C++ target:
// //rs_bindings_from_cc/test/struct/inheritance:inherited_methods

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
#[cfi_encoding = "10Nonmovable"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=Nonmovable")]
pub struct Nonmovable {
    __non_field_data: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 1],
}
/// Cannot infer `Sync` because:
/// * the type isn't trivially copyable, so C++ data that isn't represented as a Rust field is stored in `Cell`s, in case it holds `mutable` state
impl !Sync for Nonmovable {}
unsafe impl ::cxx::ExternType for Nonmovable {
    type Id = ::cxx::type_id!("Nonmovable");
    type Kind = ::cxx::kind::Opaque;
}
forward_declare::unsafe_define!(forward_declare::symbol!("Nonmovable"), crate::Nonmovable);

impl ::ctor::CtorNew<()> for Nonmovable {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: ()) -> Self::CtorType {
        unsafe {
            ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                let () = args;
                crate::detail::__rust_thunk___ZN10NonmovableC1Ev(
                    __crubit_dest as *mut ::core::ffi::c_void,
                );
            })
        }
    }
}

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "4Base"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=Base")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct Base {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 1],
}
unsafe impl ::cxx::ExternType for Base {
    type Id = ::cxx::type_id!("Base");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("Base"), crate::Base);
impl Base {
    #[inline(always)]
    pub fn has_bindings<'__this>(&'__this self) -> bool {
        unsafe { self::base::has_bindings(self) }
    }
    #[inline(always)]
    pub fn no_bindings<'__this>(&'__this self, __param_0: ::ctor::Ctor![crate::Nonmovable])
    where
        for<'error> &'error (): BindingFailedFor_ZNK4Base11no_bindingsE10Nonmovable,
    {
        unsafe { self::base::no_bindings(self, __param_0) }
    }
    /// Static member functions are inherited by `Derived`, but unlike instance
    /// methods they have no implicit `this` parameter. Parameters naming the
    /// enclosing class must therefore keep their declared type in the bindings
    /// generated for `Derived`, rather than being rewritten to `Self`.
    #[inline(always)]
    pub fn static_no_params() {
        unsafe { self::base::static_no_params() }
    }
    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `a`: raw pointer
    #[inline(always)]
    pub unsafe fn static_ptr_param(a: *mut Self) {
        unsafe { self::base::static_ptr_param(a) }
    }
    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `a`: raw pointer
    /// * `b`: raw pointer
    #[inline(always)]
    pub unsafe fn static_two_ptr_params(a: *mut Self, b: *mut Self) {
        unsafe { self::base::static_two_ptr_params(a, b) }
    }
    #[inline(always)]
    pub fn static_ref_param<'a>(a: &'a Self) {
        unsafe { self::base::static_ref_param(a) }
    }
    #[inline(always)]
    pub fn static_value_param(a: Self) {
        unsafe { self::base::static_value_param(a) }
    }
    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `a`: raw pointer
    #[inline(always)]
    pub unsafe fn static_ptr_return(a: *mut Self) -> *mut crate::Base {
        unsafe { self::base::static_ptr_return(a) }
    }
    #[inline(always)]
    pub fn same_name_as_friend_of_derived<'__this>(&'__this self) -> ::ffi_11::c_int {
        unsafe { self::base::same_name_as_friend_of_derived(self) }
    }
}

impl Default for Base {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN4BaseC1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

#[diagnostic::on_unimplemented(
    message = "binding generation for function failed\nNon-movable, non-trivial_abi type 'crate::Nonmovable' is not supported by value as parameter #1"
)]
pub trait BindingFailedFor_ZNK4Base11no_bindingsE10Nonmovable {}

// error: function `Base::takes_not_crubit_enabled` could not be bound
//   Unsupported parameter type `NotCrubitEnabled* p`:
//     crubit.rs/errors/unknown_target: the type is defined in
//       rs_bindings_from_cc/test/struct/inheritance/not_crubit_enabled.h
//     which is not a public header of any Crubit-enabled target that
//       //rs_bindings_from_cc/test/struct/inheritance:inherited_methods
//     depends on directly. Either enable Crubit on the library that provides the header,
//     add that library as a direct dependency (and `#include` the header directly),
//     or move the type to a public header.

// error: function `Base::returns_not_crubit_enabled` could not be bound
//   Unsupported return type `NotCrubitEnabled*`:
//     crubit.rs/errors/unknown_target: the type is defined in
//       rs_bindings_from_cc/test/struct/inheritance/not_crubit_enabled.h
//     which is not a public header of any Crubit-enabled target that
//       //rs_bindings_from_cc/test/struct/inheritance:inherited_methods
//     depends on directly. Either enable Crubit on the library that provides the header,
//     add that library as a direct dependency (and `#include` the header directly),
//     or move the type to a public header.

// error: function `Base::overloaded` could not be bound
//   Cannot generate bindings for overloaded function

// error: function `Base::overloaded` could not be bound
//   Cannot generate bindings for overloaded function

/// Hidden friends are not members, so `Derived` doesn't inherit them.
#[inline(always)]
pub fn hidden_friend<'a>(a: &'a crate::Base) -> ::ffi_11::c_int {
    unsafe { crate::detail::__rust_thunk__8019ffb0__Z13hidden_friendRK4Base(a) }
}

pub mod base {
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn has_bindings<'__this>(__this: &'__this crate::Base) -> bool {
        unsafe { crate::detail::__rust_thunk___ZNK4Base12has_bindingsEv(__this) }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn no_bindings<'__this>(
        __this: &'__this crate::Base,
        __param_0: ::ctor::Ctor![crate::Nonmovable],
    ) {
        #![allow(unused_variables)]
        unreachable!(
            "This impl can never be instantiated. \
                    If this message appears at runtime, please report a crubit.rs-bug."
        )
    }
    /// Static member functions are inherited by `Derived`, but unlike instance
    /// methods they have no implicit `this` parameter. Parameters naming the
    /// enclosing class must therefore keep their declared type in the bindings
    /// generated for `Derived`, rather than being rewritten to `Self`.
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn static_no_params() {
        unsafe { crate::detail::__rust_thunk___ZN4Base16static_no_paramsEv() }
    }
    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `a`: raw pointer
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub unsafe fn static_ptr_param(a: *mut crate::Base) {
        unsafe { crate::detail::__rust_thunk___ZN4Base16static_ptr_paramEPS_(a) }
    }
    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `a`: raw pointer
    /// * `b`: raw pointer
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub unsafe fn static_two_ptr_params(a: *mut crate::Base, b: *mut crate::Base) {
        unsafe { crate::detail::__rust_thunk___ZN4Base21static_two_ptr_paramsEPS_S0_(a, b) }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn static_ref_param<'a>(a: &'a crate::Base) {
        unsafe { crate::detail::__rust_thunk___ZN4Base16static_ref_paramERKS_(a) }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn static_value_param(a: crate::Base) {
        let mut a = ::core::mem::MaybeUninit::new(a);
        unsafe { crate::detail::__rust_thunk___ZN4Base18static_value_paramES_(a.as_mut_ptr()) }
    }
    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `a`: raw pointer
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub unsafe fn static_ptr_return(a: *mut crate::Base) -> *mut crate::Base {
        unsafe { crate::detail::__rust_thunk___ZN4Base17static_ptr_returnEPS_(a) }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn same_name_as_friend_of_derived<'__this>(
        __this: &'__this crate::Base,
    ) -> ::ffi_11::c_int {
        unsafe { crate::detail::__rust_thunk___ZNK4Base30same_name_as_friend_of_derivedEv(__this) }
    }
}

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "7Derived"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=Derived")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct Derived {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 1],
}
/// Cannot infer `Send` because:
/// * base class subobjects are not represented as Rust fields
impl !Send for Derived {}
/// Cannot infer `Sync` because:
/// * base class subobjects are not represented as Rust fields
impl !Sync for Derived {}
unsafe impl ::cxx::ExternType for Derived {
    type Id = ::cxx::type_id!("Derived");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("Derived"), crate::Derived);
impl Derived {
    #[inline(always)]
    pub fn has_bindings<'__this>(&'__this self) -> bool {
        unsafe { self::derived::has_bindings(oops::Upcast::<_>::upcast(self)) }
    }
    #[inline(always)]
    pub fn no_bindings<'__this>(&'__this self, __param_0: ::ctor::Ctor![crate::Nonmovable])
    where
        for<'error> &'error (): BindingFailedFor_7Derived__ZNK4Base11no_bindingsE10Nonmovable,
    {
        unsafe { self::derived::no_bindings(oops::Upcast::<_>::upcast(self), __param_0) }
    }
    #[inline(always)]
    pub fn same_name_as_friend_of_derived<'__this>(&'__this self) -> ::ffi_11::c_int {
        unsafe { self::derived::same_name_as_friend_of_derived(oops::Upcast::<_>::upcast(self)) }
    }
    /// Static member functions are inherited by `Derived`, but unlike instance
    /// methods they have no implicit `this` parameter. Parameters naming the
    /// enclosing class must therefore keep their declared type in the bindings
    /// generated for `Derived`, rather than being rewritten to `Self`.
    #[inline(always)]
    pub fn static_no_params() {
        unsafe { self::derived::static_no_params() }
    }
    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `a`: raw pointer
    #[inline(always)]
    pub unsafe fn static_ptr_param(a: *mut crate::Base) {
        unsafe { self::derived::static_ptr_param(a) }
    }
    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `a`: raw pointer
    #[inline(always)]
    pub unsafe fn static_ptr_return(a: *mut crate::Base) -> *mut crate::Base {
        unsafe { self::derived::static_ptr_return(a) }
    }
    #[inline(always)]
    pub fn static_ref_param<'a>(a: &'a crate::Base) {
        unsafe { self::derived::static_ref_param(a) }
    }
    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `a`: raw pointer
    /// * `b`: raw pointer
    #[inline(always)]
    pub unsafe fn static_two_ptr_params(a: *mut crate::Base, b: *mut crate::Base) {
        unsafe { self::derived::static_two_ptr_params(a, b) }
    }
    #[inline(always)]
    pub fn static_value_param(a: crate::Base) {
        unsafe { self::derived::static_value_param(a) }
    }
}

impl Default for Derived {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN7DerivedC1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

/// A hidden friend is not a member, so it doesn't hide the inherited method
/// with the same name.
#[inline(always)]
pub fn same_name_as_friend_of_derived<'a>(a: &'a crate::Derived) -> ::ffi_11::c_int {
    unsafe { crate::detail::__rust_thunk__018adc5e__Z30same_name_as_friend_of_derivedRK7Derived(a) }
}

#[diagnostic::on_unimplemented(
    message = "binding generation for function failed\nNon-movable, non-trivial_abi type 'crate::Nonmovable' is not supported by value as parameter #1"
)]
pub trait BindingFailedFor_7Derived__ZNK4Base11no_bindingsE10Nonmovable {}

unsafe impl oops::Inherits<crate::Base> for crate::Derived {
    unsafe fn upcast_ptr(derived: *const Self) -> *const crate::Base {
        unsafe { (derived as *const _ as *const u8).offset(0) as *const crate::Base }
    }
}

pub mod derived {
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn has_bindings<'__this>(__this: &'__this crate::Base) -> bool {
        unsafe { crate::detail::__rust_thunk___ZNK4Base12has_bindingsEv(__this) }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn no_bindings<'__this>(
        __this: &'__this crate::Base,
        __param_0: ::ctor::Ctor![crate::Nonmovable],
    ) {
        #![allow(unused_variables)]
        unreachable!(
            "This impl can never be instantiated. \
                    If this message appears at runtime, please report a crubit.rs-bug."
        )
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn same_name_as_friend_of_derived<'__this>(
        __this: &'__this crate::Base,
    ) -> ::ffi_11::c_int {
        unsafe { crate::detail::__rust_thunk___ZNK4Base30same_name_as_friend_of_derivedEv(__this) }
    }
    /// Static member functions are inherited by `Derived`, but unlike instance
    /// methods they have no implicit `this` parameter. Parameters naming the
    /// enclosing class must therefore keep their declared type in the bindings
    /// generated for `Derived`, rather than being rewritten to `Self`.
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn static_no_params() {
        unsafe { crate::detail::__rust_thunk___ZN4Base16static_no_paramsEv() }
    }
    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `a`: raw pointer
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub unsafe fn static_ptr_param(a: *mut crate::Base) {
        unsafe { crate::detail::__rust_thunk___ZN4Base16static_ptr_paramEPS_(a) }
    }
    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `a`: raw pointer
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub unsafe fn static_ptr_return(a: *mut crate::Base) -> *mut crate::Base {
        unsafe { crate::detail::__rust_thunk___ZN4Base17static_ptr_returnEPS_(a) }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn static_ref_param<'a>(a: &'a crate::Base) {
        unsafe { crate::detail::__rust_thunk___ZN4Base16static_ref_paramERKS_(a) }
    }
    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `a`: raw pointer
    /// * `b`: raw pointer
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub unsafe fn static_two_ptr_params(a: *mut crate::Base, b: *mut crate::Base) {
        unsafe { crate::detail::__rust_thunk___ZN4Base21static_two_ptr_paramsEPS_S0_(a, b) }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn static_value_param(a: crate::Base) {
        let mut a = ::core::mem::MaybeUninit::new(a);
        unsafe { crate::detail::__rust_thunk___ZN4Base18static_value_paramES_(a.as_mut_ptr()) }
    }
}

/// Base class methods hidden by a derived or intermediate class (b/600186948).
#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "10HiddenBase"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=HiddenBase")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct HiddenBase {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 1],
}
unsafe impl ::cxx::ExternType for HiddenBase {
    type Id = ::cxx::type_id!("HiddenBase");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("HiddenBase"), crate::HiddenBase);
impl HiddenBase {
    #[inline(always)]
    pub fn Value() -> ::ffi_11::c_int {
        unsafe { self::hidden_base::Value() }
    }
    #[inline(always)]
    pub fn Unhidden() -> ::ffi_11::c_int {
        unsafe { self::hidden_base::Unhidden() }
    }
}

impl Default for HiddenBase {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN10HiddenBaseC1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

pub mod hidden_base {
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn Value() -> ::ffi_11::c_int {
        unsafe { crate::detail::__rust_thunk___ZN10HiddenBase5ValueEv() }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn Unhidden() -> ::ffi_11::c_int {
        unsafe { crate::detail::__rust_thunk___ZN10HiddenBase8UnhiddenEv() }
    }
}

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "12HidingMiddle"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=HidingMiddle")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct HidingMiddle {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 1],
}
/// Cannot infer `Send` because:
/// * base class subobjects are not represented as Rust fields
impl !Send for HidingMiddle {}
/// Cannot infer `Sync` because:
/// * base class subobjects are not represented as Rust fields
impl !Sync for HidingMiddle {}
unsafe impl ::cxx::ExternType for HidingMiddle {
    type Id = ::cxx::type_id!("HidingMiddle");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("HidingMiddle"), crate::HidingMiddle);
impl HidingMiddle {
    #[inline(always)]
    pub fn Value() -> ::ffi_11::c_int {
        unsafe { self::hiding_middle::Value() }
    }
    #[inline(always)]
    pub fn Unhidden() -> ::ffi_11::c_int {
        unsafe { self::hiding_middle::Unhidden() }
    }
}

impl Default for HidingMiddle {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN12HidingMiddleC1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

unsafe impl oops::Inherits<crate::HiddenBase> for crate::HidingMiddle {
    unsafe fn upcast_ptr(derived: *const Self) -> *const crate::HiddenBase {
        unsafe { (derived as *const _ as *const u8).offset(0) as *const crate::HiddenBase }
    }
}

pub mod hiding_middle {
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn Value() -> ::ffi_11::c_int {
        unsafe { crate::detail::__rust_thunk___ZN12HidingMiddle5ValueEv() }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn Unhidden() -> ::ffi_11::c_int {
        unsafe { crate::detail::__rust_thunk___ZN10HiddenBase8UnhiddenEv() }
    }
}

/// `HidingLeaf` inherits `HidingMiddle::Value`, which hides `HiddenBase::Value`.
#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "10HidingLeaf"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=HidingLeaf")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct HidingLeaf {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 1],
}
/// Cannot infer `Send` because:
/// * base class subobjects are not represented as Rust fields
impl !Send for HidingLeaf {}
/// Cannot infer `Sync` because:
/// * base class subobjects are not represented as Rust fields
impl !Sync for HidingLeaf {}
unsafe impl ::cxx::ExternType for HidingLeaf {
    type Id = ::cxx::type_id!("HidingLeaf");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("HidingLeaf"), crate::HidingLeaf);
impl HidingLeaf {
    #[inline(always)]
    pub fn Unhidden() -> ::ffi_11::c_int {
        unsafe { self::hiding_leaf::Unhidden() }
    }
    #[inline(always)]
    pub fn Value() -> ::ffi_11::c_int {
        unsafe { self::hiding_leaf::Value() }
    }
}

impl Default for HidingLeaf {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN10HidingLeafC1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

unsafe impl oops::Inherits<crate::HidingMiddle> for crate::HidingLeaf {
    unsafe fn upcast_ptr(derived: *const Self) -> *const crate::HidingMiddle {
        unsafe { (derived as *const _ as *const u8).offset(0) as *const crate::HidingMiddle }
    }
}

unsafe impl oops::Inherits<crate::HiddenBase> for crate::HidingLeaf {
    unsafe fn upcast_ptr(derived: *const Self) -> *const crate::HiddenBase {
        unsafe { (derived as *const _ as *const u8).offset(0) as *const crate::HiddenBase }
    }
}

pub mod hiding_leaf {
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn Unhidden() -> ::ffi_11::c_int {
        unsafe { crate::detail::__rust_thunk___ZN10HiddenBase8UnhiddenEv() }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn Value() -> ::ffi_11::c_int {
        unsafe { crate::detail::__rust_thunk___ZN12HidingMiddle5ValueEv() }
    }
}

/// `BlockedMiddle` is not `Copy` (protected destructor), so `BlockedLeaf`
/// (which is `Copy`) cannot upcast to it; `HiddenBase::Value` must still stay
/// hidden on `BlockedLeaf`.
#[cfi_encoding = "13BlockedMiddle"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=BlockedMiddle")]
pub struct BlockedMiddle {
    __non_field_data: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 1],
}
/// Cannot infer `Send` because:
/// * base class subobjects are not represented as Rust fields
impl !Send for BlockedMiddle {}
/// Cannot infer `Sync` because:
/// * base class subobjects are not represented as Rust fields
impl !Sync for BlockedMiddle {}
unsafe impl ::cxx::ExternType for BlockedMiddle {
    type Id = ::cxx::type_id!("BlockedMiddle");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("BlockedMiddle"), crate::BlockedMiddle);
impl BlockedMiddle {
    #[inline(always)]
    pub fn Value() -> ::ffi_11::c_int {
        unsafe { self::blocked_middle::Value() }
    }
    #[inline(always)]
    pub fn Unhidden() -> ::ffi_11::c_int {
        unsafe { self::blocked_middle::Unhidden() }
    }
}

#[diagnostic::on_unimplemented(
    message = "binding generation for function failed\n`BlockedMiddle` can't be used by-value because it has a non-public or deleted destructor"
)]
pub trait BindingFailedFor_ZN13BlockedMiddleC1Ev {}
impl Default for BlockedMiddle
where
    for<'error> &'error (): BindingFailedFor_ZN13BlockedMiddleC1Ev,
{
    #[inline(always)]
    fn default() -> Self {
        #![allow(unused_variables)]
        unreachable!(
            "This impl can never be instantiated. \
                    If this message appears at runtime, please report a crubit.rs-bug."
        )
    }
}

#[diagnostic::on_unimplemented(
    message = "binding generation for function failed\n`BlockedMiddle` can't be used by-value because it has a non-public or deleted destructor"
)]
pub trait BindingFailedFor_ZN13BlockedMiddleC1ERKS_ {}
impl Clone for BlockedMiddle
where
    for<'error> &'error (): BindingFailedFor_ZN13BlockedMiddleC1ERKS_,
{
    #[inline(always)]
    fn clone<'__param_0>(&'__param_0 self) -> Self {
        #![allow(unused_variables)]
        unreachable!(
            "This impl can never be instantiated. \
                    If this message appears at runtime, please report a crubit.rs-bug."
        )
    }
}

impl<'__param_0> ::ctor::UnpinAssign<&'__param_0 Self> for BlockedMiddle {
    #[inline(always)]
    fn unpin_assign<'__this>(&'__this mut self, __param_0: &'__param_0 Self) {
        unsafe {
            crate::detail::__rust_thunk___ZN13BlockedMiddleaSERKS_(self, __param_0);
        }
    }
}

unsafe impl oops::Inherits<crate::HiddenBase> for crate::BlockedMiddle {
    unsafe fn upcast_ptr(derived: *const Self) -> *const crate::HiddenBase {
        unsafe { (derived as *const _ as *const u8).offset(0) as *const crate::HiddenBase }
    }
}

pub mod blocked_middle {
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn Value() -> ::ffi_11::c_int {
        unsafe { crate::detail::__rust_thunk___ZN13BlockedMiddle5ValueEv() }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn Unhidden() -> ::ffi_11::c_int {
        unsafe { crate::detail::__rust_thunk___ZN10HiddenBase8UnhiddenEv() }
    }
}

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "11BlockedLeaf"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=BlockedLeaf")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct BlockedLeaf {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 1],
}
/// Cannot infer `Send` because:
/// * base class subobjects are not represented as Rust fields
impl !Send for BlockedLeaf {}
/// Cannot infer `Sync` because:
/// * base class subobjects are not represented as Rust fields
impl !Sync for BlockedLeaf {}
unsafe impl ::cxx::ExternType for BlockedLeaf {
    type Id = ::cxx::type_id!("BlockedLeaf");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("BlockedLeaf"), crate::BlockedLeaf);
impl BlockedLeaf {
    #[inline(always)]
    pub fn Unhidden() -> ::ffi_11::c_int {
        unsafe { self::blocked_leaf::Unhidden() }
    }
}

impl Default for BlockedLeaf {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN11BlockedLeafC1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

// 'BlockedLeaf' cannot be upcasted to 'BlockedMiddle' because 'BlockedMiddle' may have interior mutability, but 'BlockedLeaf' represents it as immutable bytes (b/481405536).

unsafe impl oops::Inherits<crate::HiddenBase> for crate::BlockedLeaf {
    unsafe fn upcast_ptr(derived: *const Self) -> *const crate::HiddenBase {
        unsafe { (derived as *const _ as *const u8).offset(0) as *const crate::HiddenBase }
    }
}

pub mod blocked_leaf {
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn Unhidden() -> ::ffi_11::c_int {
        unsafe { crate::detail::__rust_thunk___ZN10HiddenBase8UnhiddenEv() }
    }
}

// error: class `TemplateHidingMiddle` could not be bound
//   Class templates are not yet supported

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "18TemplateHidingLeaf"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=TemplateHidingLeaf")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct TemplateHidingLeaf {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 1],
}
/// Cannot infer `Send` because:
/// * base class subobjects are not represented as Rust fields
impl !Send for TemplateHidingLeaf {}
/// Cannot infer `Sync` because:
/// * base class subobjects are not represented as Rust fields
impl !Sync for TemplateHidingLeaf {}
unsafe impl ::cxx::ExternType for TemplateHidingLeaf {
    type Id = ::cxx::type_id!("TemplateHidingLeaf");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("TemplateHidingLeaf"),
    crate::TemplateHidingLeaf
);
impl TemplateHidingLeaf {
    #[inline(always)]
    pub fn Unhidden() -> ::ffi_11::c_int {
        unsafe { self::template_hiding_leaf::Unhidden() }
    }
}

impl Default for TemplateHidingLeaf {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN18TemplateHidingLeafC1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

unsafe impl oops::Inherits<crate::HiddenBase> for crate::TemplateHidingLeaf {
    unsafe fn upcast_ptr(derived: *const Self) -> *const crate::HiddenBase {
        unsafe { (derived as *const _ as *const u8).offset(0) as *const crate::HiddenBase }
    }
}

pub mod template_hiding_leaf {
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn Unhidden() -> ::ffi_11::c_int {
        unsafe { crate::detail::__rust_thunk___ZN10HiddenBase8UnhiddenEv() }
    }
}

mod detail {
    #[allow(unused_imports)]
    use super::*;
    unsafe extern "C" {
        pub(crate) unsafe fn __rust_thunk___ZN10NonmovableC1Ev(__this: *mut ::core::ffi::c_void);
        pub(crate) unsafe fn __rust_thunk___ZN4BaseC1Ev(__this: *mut ::core::ffi::c_void);
        pub(crate) unsafe fn __rust_thunk___ZNK4Base12has_bindingsEv<'__this>(
            __this: &'__this crate::Base,
        ) -> bool;
        pub(crate) unsafe fn __rust_thunk___ZN4Base16static_no_paramsEv();
        pub(crate) unsafe fn __rust_thunk___ZN4Base16static_ptr_paramEPS_(a: *mut crate::Base);
        pub(crate) unsafe fn __rust_thunk___ZN4Base21static_two_ptr_paramsEPS_S0_(
            a: *mut crate::Base,
            b: *mut crate::Base,
        );
        pub(crate) unsafe fn __rust_thunk___ZN4Base16static_ref_paramERKS_<'a>(a: &'a crate::Base);
        pub(crate) unsafe fn __rust_thunk___ZN4Base18static_value_paramES_(a: *mut crate::Base);
        pub(crate) unsafe fn __rust_thunk___ZN4Base17static_ptr_returnEPS_(
            a: *mut crate::Base,
        ) -> *mut crate::Base;
        pub(crate) unsafe fn __rust_thunk__8019ffb0__Z13hidden_friendRK4Base<'a>(
            a: &'a crate::Base,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___ZNK4Base30same_name_as_friend_of_derivedEv<'__this>(
            __this: &'__this crate::Base,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___ZN7DerivedC1Ev(__this: *mut ::core::ffi::c_void);
        pub(crate) unsafe fn __rust_thunk__018adc5e__Z30same_name_as_friend_of_derivedRK7Derived<
            'a,
        >(
            a: &'a crate::Derived,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___ZN10HiddenBaseC1Ev(__this: *mut ::core::ffi::c_void);
        pub(crate) unsafe fn __rust_thunk___ZN10HiddenBase5ValueEv() -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___ZN10HiddenBase8UnhiddenEv() -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___ZN12HidingMiddleC1Ev(__this: *mut ::core::ffi::c_void);
        pub(crate) unsafe fn __rust_thunk___ZN12HidingMiddle5ValueEv() -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___ZN10HidingLeafC1Ev(__this: *mut ::core::ffi::c_void);
        pub(crate) unsafe fn __rust_thunk___ZN13BlockedMiddleaSERKS_<'__param_0, '__this>(
            __this: &'__this mut crate::BlockedMiddle,
            __param_0: &'__param_0 crate::BlockedMiddle,
        ) -> &'__this mut crate::BlockedMiddle;
        pub(crate) unsafe fn __rust_thunk___ZN13BlockedMiddle5ValueEv() -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___ZN11BlockedLeafC1Ev(__this: *mut ::core::ffi::c_void);
        pub(crate) unsafe fn __rust_thunk___ZN18TemplateHidingLeafC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
    }
}

const _: () = {
    assert!(::core::mem::size_of::<crate::Nonmovable>() == 1);
    assert!(::core::mem::align_of::<crate::Nonmovable>() == 1);
    static_assertions::assert_not_impl_any!(crate::Nonmovable: Copy,Drop);

    assert!(::core::mem::size_of::<crate::Base>() == 1);
    assert!(::core::mem::align_of::<crate::Base>() == 1);
    static_assertions::assert_impl_all!(crate::Base: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::Base: Drop);

    assert!(::core::mem::size_of::<crate::Derived>() == 1);
    assert!(::core::mem::align_of::<crate::Derived>() == 1);
    static_assertions::assert_impl_all!(crate::Derived: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::Derived: Drop);

    assert!(::core::mem::size_of::<crate::HiddenBase>() == 1);
    assert!(::core::mem::align_of::<crate::HiddenBase>() == 1);
    static_assertions::assert_impl_all!(crate::HiddenBase: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::HiddenBase: Drop);

    assert!(::core::mem::size_of::<crate::HidingMiddle>() == 1);
    assert!(::core::mem::align_of::<crate::HidingMiddle>() == 1);
    static_assertions::assert_impl_all!(crate::HidingMiddle: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::HidingMiddle: Drop);

    assert!(::core::mem::size_of::<crate::HidingLeaf>() == 1);
    assert!(::core::mem::align_of::<crate::HidingLeaf>() == 1);
    static_assertions::assert_impl_all!(crate::HidingLeaf: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::HidingLeaf: Drop);

    assert!(::core::mem::size_of::<crate::BlockedMiddle>() == 1);
    assert!(::core::mem::align_of::<crate::BlockedMiddle>() == 1);
    static_assertions::assert_not_impl_any!(crate::BlockedMiddle: Copy,Drop);

    assert!(::core::mem::size_of::<crate::BlockedLeaf>() == 1);
    assert!(::core::mem::align_of::<crate::BlockedLeaf>() == 1);
    static_assertions::assert_impl_all!(crate::BlockedLeaf: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::BlockedLeaf: Drop);

    assert!(::core::mem::size_of::<crate::TemplateHidingLeaf>() == 1);
    assert!(::core::mem::align_of::<crate::TemplateHidingLeaf>() == 1);
    static_assertions::assert_impl_all!(crate::TemplateHidingLeaf: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::TemplateHidingLeaf: Drop);
};
