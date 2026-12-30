// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated Rust bindings for the following C++ target:
// //rs_bindings_from_cc/test/golden:inheritance_cc

#![rustfmt::skip]
#![feature(cfi_encoding, custom_inner_attributes, impl_trait_in_assoc_type, negative_impls)]
#![allow(stable_features)]
#![allow(improper_ctypes)]
#![allow(nonstandard_style)]
#![allow(unused)]
#![allow(deprecated)]
#![allow(unknown_lints, suspicious_runtime_symbol_definitions)]
#![deny(warnings)]
/// Using classes to force these to be non-POD.
/// In the Itanium ABI, the tail padding of POD types cannot be reused by other
/// objects, even if the POD type is potentially-overlapping.
#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "5Base0"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=Base0")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct Base0 {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 1],
}
unsafe impl ::cxx::ExternType for Base0 {
    type Id = ::cxx::type_id!("Base0");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("Base0"), crate::Base0);

impl Default for Base0 {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN5Base0C1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "5Base1"]
#[repr(C, align(8))]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=Base1")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct Base1 {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
    /// Reason for representing this field as a blob of bytes:
    /// Types of non-public C++ fields can be elided away
    pub(crate) b1_1_: [::core::mem::MaybeUninit<u8>; 8],
    /// Reason for representing this field as a blob of bytes:
    /// Types of non-public C++ fields can be elided away
    pub(crate) b1_2_: [::core::mem::MaybeUninit<u8>; 8],
}
/// Cannot infer `Send` because:
/// * fields `b1_1_`, `b1_2_` are represented as opaque bytes
impl !Send for Base1 {}
/// Cannot infer `Sync` because:
/// * fields `b1_1_`, `b1_2_` are represented as opaque bytes
impl !Sync for Base1 {}
unsafe impl ::cxx::ExternType for Base1 {
    type Id = ::cxx::type_id!("Base1");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("Base1"), crate::Base1);

impl Default for Base1 {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN5Base1C1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "5Base2"]
#[repr(C, align(2))]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=Base2")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct Base2 {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
    /// Reason for representing this field as a blob of bytes:
    /// Types of non-public C++ fields can be elided away
    pub(crate) b2_1_: [::core::mem::MaybeUninit<u8>; 2],
}
/// Cannot infer `Send` because:
/// * field `b2_1_` is represented as opaque bytes
impl !Send for Base2 {}
/// Cannot infer `Sync` because:
/// * field `b2_1_` is represented as opaque bytes
impl !Sync for Base2 {}
unsafe impl ::cxx::ExternType for Base2 {
    type Id = ::cxx::type_id!("Base2");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("Base2"), crate::Base2);

impl Default for Base2 {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN5Base2C1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "7Derived"]
#[repr(C, align(8))]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=Derived")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct Derived {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 12],
    pub derived_1: ::ffi_11::c_char,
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

unsafe impl oops::Inherits<crate::Base0> for crate::Derived {
    unsafe fn upcast_ptr(derived: *const Self) -> *const crate::Base0 {
        unsafe { (derived as *const _ as *const u8).offset(0) as *const crate::Base0 }
    }
}

unsafe impl oops::Inherits<crate::Base1> for crate::Derived {
    unsafe fn upcast_ptr(derived: *const Self) -> *const crate::Base1 {
        unsafe { (derived as *const _ as *const u8).offset(0) as *const crate::Base1 }
    }
}

unsafe impl oops::Inherits<crate::Base2> for crate::Derived {
    unsafe fn upcast_ptr(derived: *const Self) -> *const crate::Base2 {
        unsafe { (derived as *const _ as *const u8).offset(10) as *const crate::Base2 }
    }
}

/// Not Rust-movable: type has virtual bases
#[::ctor::recursively_pinned]
#[cfi_encoding = "12VirtualBase1"]
#[repr(C, align(8))]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=VirtualBase1")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct VirtualBase1 {
    __non_field_data: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 24],
}
/// Cannot infer `Send` because:
/// * base class subobjects are not represented as Rust fields
impl !Send for VirtualBase1 {}
/// Cannot infer `Sync` because:
/// * base class subobjects are not represented as Rust fields
impl !Sync for VirtualBase1 {}
unsafe impl ::cxx::ExternType for VirtualBase1 {
    type Id = ::cxx::type_id!("VirtualBase1");
    type Kind = ::cxx::kind::Opaque;
}
forward_declare::unsafe_define!(forward_declare::symbol!("VirtualBase1"), crate::VirtualBase1);

impl ::ctor::CtorNew<()> for VirtualBase1 {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: ()) -> Self::CtorType {
        unsafe {
            ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                let () = args;
                crate::detail::__rust_thunk___ZN12VirtualBase1C1Ev(
                    __crubit_dest as *mut ::core::ffi::c_void,
                );
            })
        }
    }
}

impl<'__param_0> ::ctor::CtorNew<&'__param_0 Self> for VirtualBase1 {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: &'__param_0 Self) -> Self::CtorType {
        unsafe {
            ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                let mut __param_0 = args;
                crate::detail::__rust_thunk___ZN12VirtualBase1C1ERKS_(
                    __crubit_dest as *mut ::core::ffi::c_void,
                    __param_0,
                );
            })
        }
    }
}
impl<'__param_0> ::ctor::CtorNew<(&'__param_0 Self,)> for VirtualBase1 {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: (&'__param_0 Self,)) -> Self::CtorType {
        let (arg,) = args;
        <Self as ::ctor::CtorNew<&'__param_0 Self>>::ctor_new(arg)
    }
}

impl<'__unelided> ::ctor::CtorNew<::ctor::RvalueReference<'__unelided, Self>> for VirtualBase1 {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: ::ctor::RvalueReference<'__unelided, Self>) -> Self::CtorType {
        unsafe {
            ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                let mut __param_0 = args;
                crate::detail::__rust_thunk___ZN12VirtualBase1C1EOS_(
                    __crubit_dest as *mut ::core::ffi::c_void,
                    __param_0,
                );
            })
        }
    }
}
impl<'__unelided> ::ctor::CtorNew<(::ctor::RvalueReference<'__unelided, Self>,)> for VirtualBase1 {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: (::ctor::RvalueReference<'__unelided, Self>,)) -> Self::CtorType {
        let (arg,) = args;
        <Self as ::ctor::CtorNew<::ctor::RvalueReference<'__unelided, Self>>>::ctor_new(arg)
    }
}

impl<'__param_0> ::ctor::Assign<&'__param_0 Self> for VirtualBase1 {
    #[inline(always)]
    fn assign<'__this>(self: ::core::pin::Pin<&'__this mut Self>, __param_0: &'__param_0 Self) {
        unsafe {
            crate::detail::__rust_thunk___ZN12VirtualBase1aSERKS_(self, __param_0);
        }
    }
}

impl ::ctor::Assign<::ctor::RvalueReference<'_, Self>> for VirtualBase1 {
    #[inline(always)]
    fn assign<'__this>(
        self: ::core::pin::Pin<&'__this mut Self>,
        __param_0: ::ctor::RvalueReference<'_, Self>,
    ) {
        unsafe {
            crate::detail::__rust_thunk___ZN12VirtualBase1aSEOS_(self, __param_0);
        }
    }
}

unsafe impl oops::InheritsVirtual<crate::Base1> for crate::VirtualBase1 {
    unsafe fn upcast_ptr_to_virtual_base(derived: *const Self) -> *const crate::Base1 {
        unsafe {
            crate::detail::__crubit_dynamic_upcast__12VirtualBase1__to__5Base1___2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fgolden_3ainheritance_5fcc(derived)
        }
    }
}

/// Not Rust-movable: type has virtual bases
#[::ctor::recursively_pinned]
#[cfi_encoding = "12VirtualBase2"]
#[repr(C, align(8))]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=VirtualBase2")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct VirtualBase2 {
    __non_field_data: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 24],
}
/// Cannot infer `Send` because:
/// * base class subobjects are not represented as Rust fields
impl !Send for VirtualBase2 {}
/// Cannot infer `Sync` because:
/// * base class subobjects are not represented as Rust fields
impl !Sync for VirtualBase2 {}
unsafe impl ::cxx::ExternType for VirtualBase2 {
    type Id = ::cxx::type_id!("VirtualBase2");
    type Kind = ::cxx::kind::Opaque;
}
forward_declare::unsafe_define!(forward_declare::symbol!("VirtualBase2"), crate::VirtualBase2);

impl ::ctor::CtorNew<()> for VirtualBase2 {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: ()) -> Self::CtorType {
        unsafe {
            ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                let () = args;
                crate::detail::__rust_thunk___ZN12VirtualBase2C1Ev(
                    __crubit_dest as *mut ::core::ffi::c_void,
                );
            })
        }
    }
}

impl<'__param_0> ::ctor::CtorNew<&'__param_0 Self> for VirtualBase2 {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: &'__param_0 Self) -> Self::CtorType {
        unsafe {
            ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                let mut __param_0 = args;
                crate::detail::__rust_thunk___ZN12VirtualBase2C1ERKS_(
                    __crubit_dest as *mut ::core::ffi::c_void,
                    __param_0,
                );
            })
        }
    }
}
impl<'__param_0> ::ctor::CtorNew<(&'__param_0 Self,)> for VirtualBase2 {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: (&'__param_0 Self,)) -> Self::CtorType {
        let (arg,) = args;
        <Self as ::ctor::CtorNew<&'__param_0 Self>>::ctor_new(arg)
    }
}

impl<'__unelided> ::ctor::CtorNew<::ctor::RvalueReference<'__unelided, Self>> for VirtualBase2 {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: ::ctor::RvalueReference<'__unelided, Self>) -> Self::CtorType {
        unsafe {
            ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                let mut __param_0 = args;
                crate::detail::__rust_thunk___ZN12VirtualBase2C1EOS_(
                    __crubit_dest as *mut ::core::ffi::c_void,
                    __param_0,
                );
            })
        }
    }
}
impl<'__unelided> ::ctor::CtorNew<(::ctor::RvalueReference<'__unelided, Self>,)> for VirtualBase2 {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: (::ctor::RvalueReference<'__unelided, Self>,)) -> Self::CtorType {
        let (arg,) = args;
        <Self as ::ctor::CtorNew<::ctor::RvalueReference<'__unelided, Self>>>::ctor_new(arg)
    }
}

impl<'__param_0> ::ctor::Assign<&'__param_0 Self> for VirtualBase2 {
    #[inline(always)]
    fn assign<'__this>(self: ::core::pin::Pin<&'__this mut Self>, __param_0: &'__param_0 Self) {
        unsafe {
            crate::detail::__rust_thunk___ZN12VirtualBase2aSERKS_(self, __param_0);
        }
    }
}

impl ::ctor::Assign<::ctor::RvalueReference<'_, Self>> for VirtualBase2 {
    #[inline(always)]
    fn assign<'__this>(
        self: ::core::pin::Pin<&'__this mut Self>,
        __param_0: ::ctor::RvalueReference<'_, Self>,
    ) {
        unsafe {
            crate::detail::__rust_thunk___ZN12VirtualBase2aSEOS_(self, __param_0);
        }
    }
}

unsafe impl oops::InheritsVirtual<crate::Base1> for crate::VirtualBase2 {
    unsafe fn upcast_ptr_to_virtual_base(derived: *const Self) -> *const crate::Base1 {
        unsafe {
            crate::detail::__crubit_dynamic_upcast__12VirtualBase2__to__5Base1___2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fgolden_3ainheritance_5fcc(derived)
        }
    }
}

/// Not Rust-movable: type has virtual bases
#[::ctor::recursively_pinned]
#[cfi_encoding = "14VirtualDerived"]
#[repr(C, align(8))]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=VirtualDerived")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct VirtualDerived {
    __non_field_data: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 32],
}
/// Cannot infer `Send` because:
/// * base class subobjects are not represented as Rust fields
impl !Send for VirtualDerived {}
/// Cannot infer `Sync` because:
/// * base class subobjects are not represented as Rust fields
impl !Sync for VirtualDerived {}
unsafe impl ::cxx::ExternType for VirtualDerived {
    type Id = ::cxx::type_id!("VirtualDerived");
    type Kind = ::cxx::kind::Opaque;
}
forward_declare::unsafe_define!(forward_declare::symbol!("VirtualDerived"), crate::VirtualDerived);

impl ::ctor::CtorNew<()> for VirtualDerived {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: ()) -> Self::CtorType {
        unsafe {
            ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                let () = args;
                crate::detail::__rust_thunk___ZN14VirtualDerivedC1Ev(
                    __crubit_dest as *mut ::core::ffi::c_void,
                );
            })
        }
    }
}

impl<'__param_0> ::ctor::CtorNew<&'__param_0 Self> for VirtualDerived {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: &'__param_0 Self) -> Self::CtorType {
        unsafe {
            ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                let mut __param_0 = args;
                crate::detail::__rust_thunk___ZN14VirtualDerivedC1ERKS_(
                    __crubit_dest as *mut ::core::ffi::c_void,
                    __param_0,
                );
            })
        }
    }
}
impl<'__param_0> ::ctor::CtorNew<(&'__param_0 Self,)> for VirtualDerived {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: (&'__param_0 Self,)) -> Self::CtorType {
        let (arg,) = args;
        <Self as ::ctor::CtorNew<&'__param_0 Self>>::ctor_new(arg)
    }
}

impl<'__unelided> ::ctor::CtorNew<::ctor::RvalueReference<'__unelided, Self>> for VirtualDerived {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: ::ctor::RvalueReference<'__unelided, Self>) -> Self::CtorType {
        unsafe {
            ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                let mut __param_0 = args;
                crate::detail::__rust_thunk___ZN14VirtualDerivedC1EOS_(
                    __crubit_dest as *mut ::core::ffi::c_void,
                    __param_0,
                );
            })
        }
    }
}
impl<'__unelided> ::ctor::CtorNew<(::ctor::RvalueReference<'__unelided, Self>,)>
    for VirtualDerived
{
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: (::ctor::RvalueReference<'__unelided, Self>,)) -> Self::CtorType {
        let (arg,) = args;
        <Self as ::ctor::CtorNew<::ctor::RvalueReference<'__unelided, Self>>>::ctor_new(arg)
    }
}

impl<'__param_0> ::ctor::Assign<&'__param_0 Self> for VirtualDerived {
    #[inline(always)]
    fn assign<'__this>(self: ::core::pin::Pin<&'__this mut Self>, __param_0: &'__param_0 Self) {
        unsafe {
            crate::detail::__rust_thunk___ZN14VirtualDerivedaSERKS_(self, __param_0);
        }
    }
}

impl ::ctor::Assign<::ctor::RvalueReference<'_, Self>> for VirtualDerived {
    #[inline(always)]
    fn assign<'__this>(
        self: ::core::pin::Pin<&'__this mut Self>,
        __param_0: ::ctor::RvalueReference<'_, Self>,
    ) {
        unsafe {
            crate::detail::__rust_thunk___ZN14VirtualDerivedaSEOS_(self, __param_0);
        }
    }
}

unsafe impl oops::InheritsVirtual<crate::VirtualBase1> for crate::VirtualDerived {
    unsafe fn upcast_ptr_to_virtual_base(derived: *const Self) -> *const crate::VirtualBase1 {
        unsafe {
            crate::detail::__crubit_dynamic_upcast__14VirtualDerived__to__12VirtualBase1___2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fgolden_3ainheritance_5fcc(derived)
        }
    }
}

unsafe impl oops::InheritsVirtual<crate::Base1> for crate::VirtualDerived {
    unsafe fn upcast_ptr_to_virtual_base(derived: *const Self) -> *const crate::Base1 {
        unsafe {
            crate::detail::__crubit_dynamic_upcast__14VirtualDerived__to__5Base1___2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fgolden_3ainheritance_5fcc(derived)
        }
    }
}

unsafe impl oops::InheritsVirtual<crate::VirtualBase2> for crate::VirtualDerived {
    unsafe fn upcast_ptr_to_virtual_base(derived: *const Self) -> *const crate::VirtualBase2 {
        unsafe {
            crate::detail::__crubit_dynamic_upcast__14VirtualDerived__to__12VirtualBase2___2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fgolden_3ainheritance_5fcc(derived)
        }
    }
}

/// Not Rust-movable: type has virtual bases
#[::ctor::recursively_pinned]
#[cfi_encoding = "23VirtualDerivedWithField"]
#[repr(C, align(8))]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=VirtualDerivedWithField")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct VirtualDerivedWithField {
    __non_field_data: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 8],
    pub derived_1: ::ffi_11::c_char,
    __trailing_non_field_data: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 23],
}
/// Cannot infer `Send` because:
/// * base class subobjects are not represented as Rust fields
impl !Send for VirtualDerivedWithField {}
/// Cannot infer `Sync` because:
/// * base class subobjects are not represented as Rust fields
impl !Sync for VirtualDerivedWithField {}
unsafe impl ::cxx::ExternType for VirtualDerivedWithField {
    type Id = ::cxx::type_id!("VirtualDerivedWithField");
    type Kind = ::cxx::kind::Opaque;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("VirtualDerivedWithField"),
    crate::VirtualDerivedWithField
);

impl ::ctor::CtorNew<()> for VirtualDerivedWithField {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: ()) -> Self::CtorType {
        unsafe {
            ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                let () = args;
                crate::detail::__rust_thunk___ZN23VirtualDerivedWithFieldC1Ev(
                    __crubit_dest as *mut ::core::ffi::c_void,
                );
            })
        }
    }
}

impl<'__param_0> ::ctor::CtorNew<&'__param_0 Self> for VirtualDerivedWithField {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: &'__param_0 Self) -> Self::CtorType {
        unsafe {
            ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                let mut __param_0 = args;
                crate::detail::__rust_thunk___ZN23VirtualDerivedWithFieldC1ERKS_(
                    __crubit_dest as *mut ::core::ffi::c_void,
                    __param_0,
                );
            })
        }
    }
}
impl<'__param_0> ::ctor::CtorNew<(&'__param_0 Self,)> for VirtualDerivedWithField {
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: (&'__param_0 Self,)) -> Self::CtorType {
        let (arg,) = args;
        <Self as ::ctor::CtorNew<&'__param_0 Self>>::ctor_new(arg)
    }
}

impl<'__unelided> ::ctor::CtorNew<::ctor::RvalueReference<'__unelided, Self>>
    for VirtualDerivedWithField
{
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: ::ctor::RvalueReference<'__unelided, Self>) -> Self::CtorType {
        unsafe {
            ::ctor::FnCtor::new(move |__crubit_dest: *mut Self| {
                let mut __param_0 = args;
                crate::detail::__rust_thunk___ZN23VirtualDerivedWithFieldC1EOS_(
                    __crubit_dest as *mut ::core::ffi::c_void,
                    __param_0,
                );
            })
        }
    }
}
impl<'__unelided> ::ctor::CtorNew<(::ctor::RvalueReference<'__unelided, Self>,)>
    for VirtualDerivedWithField
{
    type CtorType = ::ctor::Ctor![Self];
    type Error = ::ctor::Infallible;
    #[inline(always)]
    fn ctor_new(args: (::ctor::RvalueReference<'__unelided, Self>,)) -> Self::CtorType {
        let (arg,) = args;
        <Self as ::ctor::CtorNew<::ctor::RvalueReference<'__unelided, Self>>>::ctor_new(arg)
    }
}

impl<'__param_0> ::ctor::Assign<&'__param_0 Self> for VirtualDerivedWithField {
    #[inline(always)]
    fn assign<'__this>(self: ::core::pin::Pin<&'__this mut Self>, __param_0: &'__param_0 Self) {
        unsafe {
            crate::detail::__rust_thunk___ZN23VirtualDerivedWithFieldaSERKS_(self, __param_0);
        }
    }
}

impl ::ctor::Assign<::ctor::RvalueReference<'_, Self>> for VirtualDerivedWithField {
    #[inline(always)]
    fn assign<'__this>(
        self: ::core::pin::Pin<&'__this mut Self>,
        __param_0: ::ctor::RvalueReference<'_, Self>,
    ) {
        unsafe {
            crate::detail::__rust_thunk___ZN23VirtualDerivedWithFieldaSEOS_(self, __param_0);
        }
    }
}

unsafe impl oops::InheritsVirtual<crate::Base1> for crate::VirtualDerivedWithField {
    unsafe fn upcast_ptr_to_virtual_base(derived: *const Self) -> *const crate::Base1 {
        unsafe {
            crate::detail::__crubit_dynamic_upcast__23VirtualDerivedWithField__to__5Base1___2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fgolden_3ainheritance_5fcc(derived)
        }
    }
}

/// Not Rust-movable: type is polymorphic
#[::ctor::recursively_pinned]
#[cfi_encoding = "15MyAbstractClass"]
#[repr(C, align(8))]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=MyAbstractClass")]
pub struct MyAbstractClass {
    __non_field_data: [::core::cell::Cell<::core::mem::MaybeUninit<u8>>; 8],
}
/// Cannot infer `Send` because:
/// * non-field data (such as a vtable pointer) is represented as opaque bytes
impl !Send for MyAbstractClass {}
/// Cannot infer `Sync` because:
/// * non-field data (such as a vtable pointer) is represented as opaque bytes
impl !Sync for MyAbstractClass {}
unsafe impl ::cxx::ExternType for MyAbstractClass {
    type Id = ::cxx::type_id!("MyAbstractClass");
    type Kind = ::cxx::kind::Opaque;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("MyAbstractClass"),
    crate::MyAbstractClass
);

// error: constructor `MyAbstractClass::MyAbstractClass` could not be bound
//   `MyAbstractClass` can't be used by-value because it has a non-public or deleted destructor

// error: constructor `MyAbstractClass::MyAbstractClass` could not be bound
//   `MyAbstractClass` can't be used by-value because it has a non-public or deleted destructor

impl<'__param_0> ::ctor::Assign<&'__param_0 Self> for MyAbstractClass {
    #[inline(always)]
    fn assign<'__this>(self: ::core::pin::Pin<&'__this mut Self>, __param_0: &'__param_0 Self) {
        unsafe {
            crate::detail::__rust_thunk___ZN15MyAbstractClassaSERKS_(self, __param_0);
        }
    }
}

/// Method inheritance
#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "11MethodBase1"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=MethodBase1")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct MethodBase1 {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 1],
}
unsafe impl ::cxx::ExternType for MethodBase1 {
    type Id = ::cxx::type_id!("MethodBase1");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("MethodBase1"), crate::MethodBase1);
impl MethodBase1 {
    #[inline(always)]
    pub fn Public<'__this>(&'__this mut self) {
        unsafe { self::method_base1::Public(self) }
    }
    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `__param_0`: raw pointer
    #[inline(always)]
    pub unsafe fn Equals<'__this>(&'__this mut self, __param_0: *const Self) {
        unsafe { self::method_base1::Equals(self, __param_0) }
    }
    #[inline(always)]
    pub fn Colliding1<'__this>(&'__this mut self) {
        unsafe { self::method_base1::Colliding1(self) }
    }
    #[inline(always)]
    pub fn Colliding2<'__this>(&'__this mut self) {
        unsafe { self::method_base1::Colliding2(self) }
    }
}

impl Default for MethodBase1 {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN11MethodBase1C1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

pub mod method_base1 {
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn Public<'__this>(__this: &'__this mut crate::MethodBase1) {
        unsafe { crate::detail::__rust_thunk___ZN11MethodBase16PublicEv(__this) }
    }
    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `__param_0`: raw pointer
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub unsafe fn Equals<'__this>(
        __this: &'__this mut crate::MethodBase1,
        __param_0: *const crate::MethodBase1,
    ) {
        unsafe { crate::detail::__rust_thunk___ZN11MethodBase16EqualsEPKS_(__this, __param_0) }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn Colliding1<'__this>(__this: &'__this mut crate::MethodBase1) {
        unsafe { crate::detail::__rust_thunk___ZN11MethodBase110Colliding1Ev(__this) }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn Colliding2<'__this>(__this: &'__this mut crate::MethodBase1) {
        unsafe { crate::detail::__rust_thunk___ZN11MethodBase110Colliding2Ev(__this) }
    }
}

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "11MethodBase2"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=MethodBase2")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct MethodBase2 {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 1],
}
unsafe impl ::cxx::ExternType for MethodBase2 {
    type Id = ::cxx::type_id!("MethodBase2");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("MethodBase2"), crate::MethodBase2);
impl MethodBase2 {
    #[inline(always)]
    pub fn Colliding1<'__this>(&'__this mut self) {
        unsafe { self::method_base2::Colliding1(self) }
    }
    #[inline(always)]
    pub fn Colliding2<'__this>(&'__this mut self) {
        unsafe { self::method_base2::Colliding2(self) }
    }
}

impl Default for MethodBase2 {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN11MethodBase2C1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

pub mod method_base2 {
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn Colliding1<'__this>(__this: &'__this mut crate::MethodBase2) {
        unsafe { crate::detail::__rust_thunk___ZN11MethodBase210Colliding1Ev(__this) }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn Colliding2<'__this>(__this: &'__this mut crate::MethodBase2) {
        unsafe { crate::detail::__rust_thunk___ZN11MethodBase210Colliding2Ev(__this) }
    }
}

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "13MethodDerived"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=MethodDerived")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct MethodDerived {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 1],
}
/// Cannot infer `Send` because:
/// * base class subobjects are not represented as Rust fields
impl !Send for MethodDerived {}
/// Cannot infer `Sync` because:
/// * base class subobjects are not represented as Rust fields
impl !Sync for MethodDerived {}
unsafe impl ::cxx::ExternType for MethodDerived {
    type Id = ::cxx::type_id!("MethodDerived");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("MethodDerived"), crate::MethodDerived);
impl MethodDerived {
    #[inline(always)]
    pub fn Colliding1<'__this>(&'__this mut self) {
        unsafe {
            self::method_derived::Colliding1(unsafe {
                &mut *oops::RawUpcast::<_>::raw_upcast(self as *mut _)
            })
        }
    }
    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `__param_0`: raw pointer
    #[inline(always)]
    pub unsafe fn Equals<'__this>(&'__this mut self, __param_0: *const crate::MethodBase1) {
        unsafe {
            self::method_derived::Equals(
                unsafe { &mut *oops::RawUpcast::<_>::raw_upcast(self as *mut _) },
                __param_0,
            )
        }
    }
    #[inline(always)]
    pub fn Public<'__this>(&'__this mut self) {
        unsafe {
            self::method_derived::Public(unsafe {
                &mut *oops::RawUpcast::<_>::raw_upcast(self as *mut _)
            })
        }
    }
}

impl Default for MethodDerived {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN13MethodDerivedC1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

// error: function `MethodDerived::Colliding1` could not be bound
//   Using-declarations of member functions are not yet supported.

// error: function `MethodDerived::Protected1` could not be bound
//   Using-declarations of member functions are not yet supported.

unsafe impl oops::Inherits<crate::MethodBase1> for crate::MethodDerived {
    unsafe fn upcast_ptr(derived: *const Self) -> *const crate::MethodBase1 {
        unsafe { (derived as *const _ as *const u8).offset(0) as *const crate::MethodBase1 }
    }
}

unsafe impl oops::Inherits<crate::MethodBase2> for crate::MethodDerived {
    unsafe fn upcast_ptr(derived: *const Self) -> *const crate::MethodBase2 {
        unsafe { (derived as *const _ as *const u8).offset(0) as *const crate::MethodBase2 }
    }
}

pub mod method_derived {
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn Colliding1<'__this>(__this: &'__this mut crate::MethodBase1) {
        unsafe { crate::detail::__rust_thunk___ZN11MethodBase110Colliding1Ev(__this) }
    }
    /// # Safety
    ///
    /// The caller must ensure that the following unsafe arguments are not misused by the function:
    /// * `__param_0`: raw pointer
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub unsafe fn Equals<'__this>(
        __this: &'__this mut crate::MethodBase1,
        __param_0: *const crate::MethodBase1,
    ) {
        unsafe { crate::detail::__rust_thunk___ZN11MethodBase16EqualsEPKS_(__this, __param_0) }
    }
    #[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: do_not_bind=")]
    #[inline(always)]
    pub fn Public<'__this>(__this: &'__this mut crate::MethodBase1) {
        unsafe { crate::detail::__rust_thunk___ZN11MethodBase16PublicEv(__this) }
    }
}

mod detail {
    #[allow(unused_imports)]
    use super::*;
    unsafe extern "C" {
        pub(crate) unsafe fn __rust_thunk___ZN5Base0C1Ev(__this: *mut ::core::ffi::c_void);
        pub(crate) unsafe fn __rust_thunk___ZN5Base1C1Ev(__this: *mut ::core::ffi::c_void);
        pub(crate) unsafe fn __rust_thunk___ZN5Base2C1Ev(__this: *mut ::core::ffi::c_void);
        pub(crate) unsafe fn __rust_thunk___ZN7DerivedC1Ev(__this: *mut ::core::ffi::c_void);
        pub(crate) unsafe fn __rust_thunk___ZN12VirtualBase1C1Ev(__this: *mut ::core::ffi::c_void);
        pub(crate) unsafe fn __rust_thunk___ZN12VirtualBase1C1ERKS_<'__param_0>(
            __this: *mut ::core::ffi::c_void,
            __param_0: &'__param_0 crate::VirtualBase1,
        );
        pub(crate) unsafe fn __rust_thunk___ZN12VirtualBase1C1EOS_<'__unelided>(
            __this: *mut ::core::ffi::c_void,
            __param_0: ::ctor::RvalueReference<'__unelided, crate::VirtualBase1>,
        );
        pub(crate) unsafe fn __rust_thunk___ZN12VirtualBase1aSERKS_<'__param_0, '__this>(
            __this: ::core::pin::Pin<&'__this mut crate::VirtualBase1>,
            __param_0: &'__param_0 crate::VirtualBase1,
        ) -> ::core::pin::Pin<&'__this mut crate::VirtualBase1>;
        pub(crate) unsafe fn __rust_thunk___ZN12VirtualBase1aSEOS_<'__this>(
            __this: ::core::pin::Pin<&'__this mut crate::VirtualBase1>,
            __param_0: ::ctor::RvalueReference<'_, crate::VirtualBase1>,
        ) -> ::core::pin::Pin<&'__this mut crate::VirtualBase1>;
        pub fn __crubit_dynamic_upcast__12VirtualBase1__to__5Base1___2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fgolden_3ainheritance_5fcc(
            from: *const crate::VirtualBase1,
        ) -> *const crate::Base1;
        pub(crate) unsafe fn __rust_thunk___ZN12VirtualBase2C1Ev(__this: *mut ::core::ffi::c_void);
        pub(crate) unsafe fn __rust_thunk___ZN12VirtualBase2C1ERKS_<'__param_0>(
            __this: *mut ::core::ffi::c_void,
            __param_0: &'__param_0 crate::VirtualBase2,
        );
        pub(crate) unsafe fn __rust_thunk___ZN12VirtualBase2C1EOS_<'__unelided>(
            __this: *mut ::core::ffi::c_void,
            __param_0: ::ctor::RvalueReference<'__unelided, crate::VirtualBase2>,
        );
        pub(crate) unsafe fn __rust_thunk___ZN12VirtualBase2aSERKS_<'__param_0, '__this>(
            __this: ::core::pin::Pin<&'__this mut crate::VirtualBase2>,
            __param_0: &'__param_0 crate::VirtualBase2,
        ) -> ::core::pin::Pin<&'__this mut crate::VirtualBase2>;
        pub(crate) unsafe fn __rust_thunk___ZN12VirtualBase2aSEOS_<'__this>(
            __this: ::core::pin::Pin<&'__this mut crate::VirtualBase2>,
            __param_0: ::ctor::RvalueReference<'_, crate::VirtualBase2>,
        ) -> ::core::pin::Pin<&'__this mut crate::VirtualBase2>;
        pub fn __crubit_dynamic_upcast__12VirtualBase2__to__5Base1___2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fgolden_3ainheritance_5fcc(
            from: *const crate::VirtualBase2,
        ) -> *const crate::Base1;
        pub(crate) unsafe fn __rust_thunk___ZN14VirtualDerivedC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
        pub(crate) unsafe fn __rust_thunk___ZN14VirtualDerivedC1ERKS_<'__param_0>(
            __this: *mut ::core::ffi::c_void,
            __param_0: &'__param_0 crate::VirtualDerived,
        );
        pub(crate) unsafe fn __rust_thunk___ZN14VirtualDerivedC1EOS_<'__unelided>(
            __this: *mut ::core::ffi::c_void,
            __param_0: ::ctor::RvalueReference<'__unelided, crate::VirtualDerived>,
        );
        pub(crate) unsafe fn __rust_thunk___ZN14VirtualDerivedaSERKS_<'__param_0, '__this>(
            __this: ::core::pin::Pin<&'__this mut crate::VirtualDerived>,
            __param_0: &'__param_0 crate::VirtualDerived,
        ) -> ::core::pin::Pin<&'__this mut crate::VirtualDerived>;
        pub(crate) unsafe fn __rust_thunk___ZN14VirtualDerivedaSEOS_<'__this>(
            __this: ::core::pin::Pin<&'__this mut crate::VirtualDerived>,
            __param_0: ::ctor::RvalueReference<'_, crate::VirtualDerived>,
        ) -> ::core::pin::Pin<&'__this mut crate::VirtualDerived>;
        pub fn __crubit_dynamic_upcast__14VirtualDerived__to__12VirtualBase1___2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fgolden_3ainheritance_5fcc(
            from: *const crate::VirtualDerived,
        ) -> *const crate::VirtualBase1;
        pub fn __crubit_dynamic_upcast__14VirtualDerived__to__5Base1___2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fgolden_3ainheritance_5fcc(
            from: *const crate::VirtualDerived,
        ) -> *const crate::Base1;
        pub fn __crubit_dynamic_upcast__14VirtualDerived__to__12VirtualBase2___2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fgolden_3ainheritance_5fcc(
            from: *const crate::VirtualDerived,
        ) -> *const crate::VirtualBase2;
        pub(crate) unsafe fn __rust_thunk___ZN23VirtualDerivedWithFieldC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
        pub(crate) unsafe fn __rust_thunk___ZN23VirtualDerivedWithFieldC1ERKS_<'__param_0>(
            __this: *mut ::core::ffi::c_void,
            __param_0: &'__param_0 crate::VirtualDerivedWithField,
        );
        pub(crate) unsafe fn __rust_thunk___ZN23VirtualDerivedWithFieldC1EOS_<'__unelided>(
            __this: *mut ::core::ffi::c_void,
            __param_0: ::ctor::RvalueReference<'__unelided, crate::VirtualDerivedWithField>,
        );
        pub(crate) unsafe fn __rust_thunk___ZN23VirtualDerivedWithFieldaSERKS_<
            '__param_0,
            '__this,
        >(
            __this: ::core::pin::Pin<&'__this mut crate::VirtualDerivedWithField>,
            __param_0: &'__param_0 crate::VirtualDerivedWithField,
        ) -> ::core::pin::Pin<&'__this mut crate::VirtualDerivedWithField>;
        pub(crate) unsafe fn __rust_thunk___ZN23VirtualDerivedWithFieldaSEOS_<'__this>(
            __this: ::core::pin::Pin<&'__this mut crate::VirtualDerivedWithField>,
            __param_0: ::ctor::RvalueReference<'_, crate::VirtualDerivedWithField>,
        ) -> ::core::pin::Pin<&'__this mut crate::VirtualDerivedWithField>;
        pub fn __crubit_dynamic_upcast__23VirtualDerivedWithField__to__5Base1___2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fgolden_3ainheritance_5fcc(
            from: *const crate::VirtualDerivedWithField,
        ) -> *const crate::Base1;
        pub(crate) unsafe fn __rust_thunk___ZN15MyAbstractClassaSERKS_<'__param_0, '__this>(
            __this: ::core::pin::Pin<&'__this mut crate::MyAbstractClass>,
            __param_0: &'__param_0 crate::MyAbstractClass,
        ) -> ::core::pin::Pin<&'__this mut crate::MyAbstractClass>;
        pub(crate) unsafe fn __rust_thunk___ZN11MethodBase1C1Ev(__this: *mut ::core::ffi::c_void);
        #[link_name = "_ZN11MethodBase16PublicEv"]
        pub(crate) unsafe fn __rust_thunk___ZN11MethodBase16PublicEv<'__this>(
            __this: &'__this mut crate::MethodBase1,
        );
        #[link_name = "_ZN11MethodBase16EqualsEPKS_"]
        pub(crate) unsafe fn __rust_thunk___ZN11MethodBase16EqualsEPKS_<'__this>(
            __this: &'__this mut crate::MethodBase1,
            __param_0: *const crate::MethodBase1,
        );
        #[link_name = "_ZN11MethodBase110Colliding1Ev"]
        pub(crate) unsafe fn __rust_thunk___ZN11MethodBase110Colliding1Ev<'__this>(
            __this: &'__this mut crate::MethodBase1,
        );
        #[link_name = "_ZN11MethodBase110Colliding2Ev"]
        pub(crate) unsafe fn __rust_thunk___ZN11MethodBase110Colliding2Ev<'__this>(
            __this: &'__this mut crate::MethodBase1,
        );
        pub(crate) unsafe fn __rust_thunk___ZN11MethodBase2C1Ev(__this: *mut ::core::ffi::c_void);
        #[link_name = "_ZN11MethodBase210Colliding1Ev"]
        pub(crate) unsafe fn __rust_thunk___ZN11MethodBase210Colliding1Ev<'__this>(
            __this: &'__this mut crate::MethodBase2,
        );
        #[link_name = "_ZN11MethodBase210Colliding2Ev"]
        pub(crate) unsafe fn __rust_thunk___ZN11MethodBase210Colliding2Ev<'__this>(
            __this: &'__this mut crate::MethodBase2,
        );
        pub(crate) unsafe fn __rust_thunk___ZN13MethodDerivedC1Ev(__this: *mut ::core::ffi::c_void);
    }
}

const _: () = {
    assert!(::core::mem::size_of::<crate::Base0>() == 1);
    assert!(::core::mem::align_of::<crate::Base0>() == 1);
    static_assertions::assert_impl_all!(crate::Base0: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::Base0: Drop);

    assert!(::core::mem::size_of::<crate::Base1>() == 16);
    assert!(::core::mem::align_of::<crate::Base1>() == 8);
    static_assertions::assert_impl_all!(crate::Base1: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::Base1: Drop);
    assert!(::core::mem::offset_of!(crate::Base1, b1_1_) == 0);
    assert!(::core::mem::offset_of!(crate::Base1, b1_2_) == 8);
    assert!(::core::mem::size_of::<crate::Base2>() == 2);
    assert!(::core::mem::align_of::<crate::Base2>() == 2);
    static_assertions::assert_impl_all!(crate::Base2: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::Base2: Drop);
    assert!(::core::mem::offset_of!(crate::Base2, b2_1_) == 0);
    assert!(::core::mem::size_of::<crate::Derived>() == 16);
    assert!(::core::mem::align_of::<crate::Derived>() == 8);
    static_assertions::assert_impl_all!(crate::Derived: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::Derived: Drop);
    assert!(::core::mem::offset_of!(crate::Derived, derived_1) == 12);
    assert!(::core::mem::size_of::<crate::VirtualBase1>() == 24);
    assert!(::core::mem::align_of::<crate::VirtualBase1>() == 8);
    static_assertions::assert_not_impl_any!(crate::VirtualBase1: Copy,Drop);

    assert!(::core::mem::size_of::<crate::VirtualBase2>() == 24);
    assert!(::core::mem::align_of::<crate::VirtualBase2>() == 8);
    static_assertions::assert_not_impl_any!(crate::VirtualBase2: Copy,Drop);

    assert!(::core::mem::size_of::<crate::VirtualDerived>() == 32);
    assert!(::core::mem::align_of::<crate::VirtualDerived>() == 8);
    static_assertions::assert_not_impl_any!(crate::VirtualDerived: Copy,Drop);

    assert!(::core::mem::size_of::<crate::VirtualDerivedWithField>() == 32);
    assert!(::core::mem::align_of::<crate::VirtualDerivedWithField>() == 8);
    static_assertions::assert_not_impl_any!(crate::VirtualDerivedWithField: Copy,Drop);
    assert!(::core::mem::offset_of!(crate::VirtualDerivedWithField, derived_1) == 8);
    assert!(::core::mem::size_of::<crate::MyAbstractClass>() == 8);
    assert!(::core::mem::align_of::<crate::MyAbstractClass>() == 8);
    static_assertions::assert_not_impl_any!(crate::MyAbstractClass: Copy,Drop);

    assert!(::core::mem::size_of::<crate::MethodBase1>() == 1);
    assert!(::core::mem::align_of::<crate::MethodBase1>() == 1);
    static_assertions::assert_impl_all!(crate::MethodBase1: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::MethodBase1: Drop);

    assert!(::core::mem::size_of::<crate::MethodBase2>() == 1);
    assert!(::core::mem::align_of::<crate::MethodBase2>() == 1);
    static_assertions::assert_impl_all!(crate::MethodBase2: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::MethodBase2: Drop);

    assert!(::core::mem::size_of::<crate::MethodDerived>() == 1);
    assert!(::core::mem::align_of::<crate::MethodDerived>() == 1);
    static_assertions::assert_impl_all!(crate::MethodDerived: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::MethodDerived: Drop);
};
