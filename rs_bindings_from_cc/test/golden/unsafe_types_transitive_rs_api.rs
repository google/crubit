// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated Rust bindings for the following C++ target:
// //rs_bindings_from_cc/test/golden:unsafe_types_transitive_cc

#![rustfmt::skip]
#![feature(cfi_encoding, custom_inner_attributes, negative_impls)]
#![allow(stable_features)]
#![allow(improper_ctypes)]
#![allow(nonstandard_style)]
#![allow(unused)]
#![allow(deprecated)]
#![allow(unknown_lints, suspicious_runtime_symbol_definitions)]
#![deny(warnings)]
/// # Safety
///
/// To call a function that accepts this type, you must uphold these requirements:
/// * Document why the following public unsafe fields of this type cannot be misused by callee:
///   * `p`: raw pointer
#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "13PublicPointer"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=PublicPointer")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct PublicPointer {
    pub p: *mut ::ffi_11::c_int,
}
unsafe impl ::cxx::ExternType for PublicPointer {
    type Id = ::cxx::type_id!("PublicPointer");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("PublicPointer"), crate::PublicPointer);

impl Default for PublicPointer {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN13PublicPointerC1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "14PrivatePointer"]
#[repr(C, align(8))]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=PrivatePointer")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct PrivatePointer {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 0],
    /// Reason for representing this field as a blob of bytes:
    /// Types of non-public C++ fields can be elided away
    pub(crate) p_: [::core::mem::MaybeUninit<u8>; 8],
}
/// Cannot infer `Send` because:
/// * field `p_` is represented as opaque bytes
impl !Send for PrivatePointer {}
/// Cannot infer `Sync` because:
/// * field `p_` is represented as opaque bytes
impl !Sync for PrivatePointer {}
unsafe impl ::cxx::ExternType for PrivatePointer {
    type Id = ::cxx::type_id!("PrivatePointer");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("PrivatePointer"), crate::PrivatePointer);

impl Default for PrivatePointer {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN14PrivatePointerC1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

/// # Safety
///
/// To call a function that accepts this type, you must uphold these requirements:
/// * Document why the following public unsafe fields of this type cannot be misused by callee:
///   * `pub`: unsafe struct (see `# Safety` notes on `PublicPointer`)
#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "23TransitivePublicPointer"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=TransitivePublicPointer")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct TransitivePublicPointer {
    pub r#pub: crate::PublicPointer,
    pub r#priv: crate::PrivatePointer,
}
unsafe impl ::cxx::ExternType for TransitivePublicPointer {
    type Id = ::cxx::type_id!("TransitivePublicPointer");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("TransitivePublicPointer"),
    crate::TransitivePublicPointer
);

impl Default for TransitivePublicPointer {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN23TransitivePublicPointerC1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

/// Unsafe: a public pointer field in a base class, directly or indirectly.
///
/// # Safety
///
/// To call a function that accepts this type, you must uphold these requirements:
/// * Uphold the safety requirements of the following unsafe base classes of this type: `PublicPointer`
#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "24DerivedFromPublicPointer"]
#[repr(C, align(8))]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=DerivedFromPublicPointer")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct DerivedFromPublicPointer {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 8],
}
/// Cannot infer `Send` because:
/// * base class subobjects are not represented as Rust fields
impl !Send for DerivedFromPublicPointer {}
/// Cannot infer `Sync` because:
/// * base class subobjects are not represented as Rust fields
impl !Sync for DerivedFromPublicPointer {}
unsafe impl ::cxx::ExternType for DerivedFromPublicPointer {
    type Id = ::cxx::type_id!("DerivedFromPublicPointer");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("DerivedFromPublicPointer"),
    crate::DerivedFromPublicPointer
);

impl Default for DerivedFromPublicPointer {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN24DerivedFromPublicPointerC1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

/// # Safety
///
/// To call a function that accepts this type, you must uphold these requirements:
/// * Uphold the safety requirements of the following unsafe base classes of this type: `DerivedFromPublicPointer`, `PublicPointer`
#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "34IndirectlyDerivedFromPublicPointer"]
#[repr(C, align(8))]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=IndirectlyDerivedFromPublicPointer")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct IndirectlyDerivedFromPublicPointer {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 8],
}
/// Cannot infer `Send` because:
/// * base class subobjects are not represented as Rust fields
impl !Send for IndirectlyDerivedFromPublicPointer {}
/// Cannot infer `Sync` because:
/// * base class subobjects are not represented as Rust fields
impl !Sync for IndirectlyDerivedFromPublicPointer {}
unsafe impl ::cxx::ExternType for IndirectlyDerivedFromPublicPointer {
    type Id = ::cxx::type_id!("IndirectlyDerivedFromPublicPointer");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("IndirectlyDerivedFromPublicPointer"),
    crate::IndirectlyDerivedFromPublicPointer
);

impl Default for IndirectlyDerivedFromPublicPointer {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN34IndirectlyDerivedFromPublicPointerC1Ev(
                &raw mut tmp as *mut _,
            );
            tmp.assume_init()
        }
    }
}

/// Safe: the base class has no unsafe fields.
#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "9NoPointer"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=NoPointer")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct NoPointer {
    pub i: ::ffi_11::c_int,
}
unsafe impl ::cxx::ExternType for NoPointer {
    type Id = ::cxx::type_id!("NoPointer");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("NoPointer"), crate::NoPointer);

impl Default for NoPointer {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN9NoPointerC1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "20DerivedFromNoPointer"]
#[repr(C, align(4))]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=DerivedFromNoPointer")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub struct DerivedFromNoPointer {
    __non_field_data: [::core::mem::MaybeUninit<u8>; 4],
}
/// Cannot infer `Send` because:
/// * base class subobjects are not represented as Rust fields
impl !Send for DerivedFromNoPointer {}
/// Cannot infer `Sync` because:
/// * base class subobjects are not represented as Rust fields
impl !Sync for DerivedFromNoPointer {}
unsafe impl ::cxx::ExternType for DerivedFromNoPointer {
    type Id = ::cxx::type_id!("DerivedFromNoPointer");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(
    forward_declare::symbol!("DerivedFromNoPointer"),
    crate::DerivedFromNoPointer
);

impl Default for DerivedFromNoPointer {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN20DerivedFromNoPointerC1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

/// # Safety
///
/// To call a function that accepts this type, you must uphold these requirements:
/// * The callee does not read an incorrect field out of the union.
#[derive(Clone, Copy, ::ctor::MoveAndAssignViaCopy)]
#[cfi_encoding = "5Union"]
#[repr(C)]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_type=Union")]
#[cfg_attr(not(doc), doc = "CRUBIT_ANNOTATE: cpp_move_constructible=")]
pub union Union {
    pub i: ::ffi_11::c_int,
    pub f: f32,
}
unsafe impl ::cxx::ExternType for Union {
    type Id = ::cxx::type_id!("Union");
    type Kind = ::cxx::kind::Trivial;
}
forward_declare::unsafe_define!(forward_declare::symbol!("Union"), crate::Union);

impl Default for Union {
    #[inline(always)]
    fn default() -> Self {
        let mut tmp = ::core::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            crate::detail::__rust_thunk___ZN5UnionC1Ev(&raw mut tmp as *mut _);
            tmp.assume_init()
        }
    }
}

/// # Safety
///
/// The caller must ensure that the following unsafe arguments are not misused by the function:
/// * `p`: raw pointer
#[inline(always)]
pub unsafe fn DerefPointer(p: *mut ::ffi_11::c_int) -> ::ffi_11::c_int {
    unsafe { crate::detail::__rust_thunk___Z12DerefPointerPi(p) }
}

/// # Safety
///
/// The caller must ensure that the following unsafe arguments are not misused by the function:
/// * `p`: unsafe struct (see `# Safety` notes on `PublicPointer`)
#[inline(always)]
pub unsafe fn DerefPublicPointer(p: crate::PublicPointer) -> ::ffi_11::c_int {
    let mut p = ::core::mem::MaybeUninit::new(p);
    unsafe { crate::detail::__rust_thunk___Z18DerefPublicPointer13PublicPointer(p.as_mut_ptr()) }
}

#[inline(always)]
pub fn DerefPrivatePointer(p: crate::PrivatePointer) -> ::ffi_11::c_int {
    let mut p = ::core::mem::MaybeUninit::new(p);
    unsafe { crate::detail::__rust_thunk___Z19DerefPrivatePointer14PrivatePointer(p.as_mut_ptr()) }
}

/// # Safety
///
/// The caller must ensure that the following unsafe arguments are not misused by the function:
/// * `p`: unsafe struct (see `# Safety` notes on `TransitivePublicPointer`)
#[inline(always)]
pub unsafe fn DerefTransitivePublicPointer(p: crate::TransitivePublicPointer) -> ::ffi_11::c_int {
    let mut p = ::core::mem::MaybeUninit::new(p);
    unsafe {
        crate::detail::__rust_thunk___Z28DerefTransitivePublicPointer23TransitivePublicPointer(
            p.as_mut_ptr(),
        )
    }
}

/// # Safety
///
/// The caller must ensure that the following unsafe arguments are not misused by the function:
/// * `p`: unsafe struct (see `# Safety` notes on `DerivedFromPublicPointer`)
#[inline(always)]
pub unsafe fn DerefDerivedFromPublicPointer(p: crate::DerivedFromPublicPointer) -> ::ffi_11::c_int {
    let mut p = ::core::mem::MaybeUninit::new(p);
    unsafe {
        crate::detail::__rust_thunk___Z29DerefDerivedFromPublicPointer24DerivedFromPublicPointer(
            p.as_mut_ptr(),
        )
    }
}

/// # Safety
///
/// The caller must ensure that the following unsafe arguments are not misused by the function:
/// * `p`: unsafe struct (see `# Safety` notes on `IndirectlyDerivedFromPublicPointer`)
#[inline(always)]
pub unsafe fn DerefIndirectlyDerivedFromPublicPointer(
    p: crate::IndirectlyDerivedFromPublicPointer,
) -> ::ffi_11::c_int {
    let mut p = ::core::mem::MaybeUninit::new(p);
    unsafe {
        crate::detail::__rust_thunk___Z39DerefIndirectlyDerivedFromPublicPointer34IndirectlyDerivedFromPublicPointer(p.as_mut_ptr())
    }
}

#[inline(always)]
pub fn ReadDerivedFromNoPointer(p: crate::DerivedFromNoPointer) -> ::ffi_11::c_int {
    let mut p = ::core::mem::MaybeUninit::new(p);
    unsafe {
        crate::detail::__rust_thunk___Z24ReadDerivedFromNoPointer20DerivedFromNoPointer(
            p.as_mut_ptr(),
        )
    }
}

/// # Safety
///
/// The caller must ensure that the following unsafe arguments are not misused by the function:
/// * `u`: unsafe union (see `# Safety` notes on `Union`)
#[inline(always)]
pub unsafe fn ReadUnion(u: crate::Union) -> ::ffi_11::c_int {
    let mut u = ::core::mem::MaybeUninit::new(u);
    unsafe { crate::detail::__rust_thunk___Z9ReadUnion5Union(u.as_mut_ptr()) }
}

mod detail {
    #[allow(unused_imports)]
    use super::*;
    unsafe extern "C" {
        pub(crate) unsafe fn __rust_thunk___ZN13PublicPointerC1Ev(__this: *mut ::core::ffi::c_void);
        pub(crate) unsafe fn __rust_thunk___ZN14PrivatePointerC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
        pub(crate) unsafe fn __rust_thunk___ZN23TransitivePublicPointerC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
        pub(crate) unsafe fn __rust_thunk___ZN24DerivedFromPublicPointerC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
        pub(crate) unsafe fn __rust_thunk___ZN34IndirectlyDerivedFromPublicPointerC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
        pub(crate) unsafe fn __rust_thunk___ZN9NoPointerC1Ev(__this: *mut ::core::ffi::c_void);
        pub(crate) unsafe fn __rust_thunk___ZN20DerivedFromNoPointerC1Ev(
            __this: *mut ::core::ffi::c_void,
        );
        pub(crate) unsafe fn __rust_thunk___ZN5UnionC1Ev(__this: *mut ::core::ffi::c_void);
        #[link_name = "_Z12DerefPointerPi"]
        pub(crate) unsafe fn __rust_thunk___Z12DerefPointerPi(
            p: *mut ::ffi_11::c_int,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___Z18DerefPublicPointer13PublicPointer(
            p: *mut crate::PublicPointer,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___Z19DerefPrivatePointer14PrivatePointer(
            p: *mut crate::PrivatePointer,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___Z28DerefTransitivePublicPointer23TransitivePublicPointer(
            p: *mut crate::TransitivePublicPointer,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___Z29DerefDerivedFromPublicPointer24DerivedFromPublicPointer(
            p: *mut crate::DerivedFromPublicPointer,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___Z39DerefIndirectlyDerivedFromPublicPointer34IndirectlyDerivedFromPublicPointer(
            p: *mut crate::IndirectlyDerivedFromPublicPointer,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___Z24ReadDerivedFromNoPointer20DerivedFromNoPointer(
            p: *mut crate::DerivedFromNoPointer,
        ) -> ::ffi_11::c_int;
        pub(crate) unsafe fn __rust_thunk___Z9ReadUnion5Union(
            u: *mut crate::Union,
        ) -> ::ffi_11::c_int;
    }
}

const _: () = {
    assert!(::core::mem::size_of::<crate::PublicPointer>() == 8);
    assert!(::core::mem::align_of::<crate::PublicPointer>() == 8);
    static_assertions::assert_impl_all!(crate::PublicPointer: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::PublicPointer: Drop);
    assert!(::core::mem::offset_of!(crate::PublicPointer, p) == 0);
    assert!(::core::mem::size_of::<crate::PrivatePointer>() == 8);
    assert!(::core::mem::align_of::<crate::PrivatePointer>() == 8);
    static_assertions::assert_impl_all!(crate::PrivatePointer: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::PrivatePointer: Drop);
    assert!(::core::mem::offset_of!(crate::PrivatePointer, p_) == 0);
    assert!(::core::mem::size_of::<crate::TransitivePublicPointer>() == 16);
    assert!(::core::mem::align_of::<crate::TransitivePublicPointer>() == 8);
    static_assertions::assert_impl_all!(crate::TransitivePublicPointer: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::TransitivePublicPointer: Drop);
    assert!(::core::mem::offset_of!(crate::TransitivePublicPointer, r#pub) == 0);
    assert!(::core::mem::offset_of!(crate::TransitivePublicPointer, r#priv) == 8);
    assert!(::core::mem::size_of::<crate::DerivedFromPublicPointer>() == 8);
    assert!(::core::mem::align_of::<crate::DerivedFromPublicPointer>() == 8);
    static_assertions::assert_impl_all!(crate::DerivedFromPublicPointer: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::DerivedFromPublicPointer: Drop);

    assert!(::core::mem::size_of::<crate::IndirectlyDerivedFromPublicPointer>() == 8);
    assert!(::core::mem::align_of::<crate::IndirectlyDerivedFromPublicPointer>() == 8);
    static_assertions::assert_impl_all!(crate::IndirectlyDerivedFromPublicPointer: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::IndirectlyDerivedFromPublicPointer: Drop);

    assert!(::core::mem::size_of::<crate::NoPointer>() == 4);
    assert!(::core::mem::align_of::<crate::NoPointer>() == 4);
    static_assertions::assert_impl_all!(crate::NoPointer: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::NoPointer: Drop);
    assert!(::core::mem::offset_of!(crate::NoPointer, i) == 0);
    assert!(::core::mem::size_of::<crate::DerivedFromNoPointer>() == 4);
    assert!(::core::mem::align_of::<crate::DerivedFromNoPointer>() == 4);
    static_assertions::assert_impl_all!(crate::DerivedFromNoPointer: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::DerivedFromNoPointer: Drop);

    assert!(::core::mem::size_of::<crate::Union>() == 4);
    assert!(::core::mem::align_of::<crate::Union>() == 4);
    static_assertions::assert_impl_all!(crate::Union: Copy,Clone);
    static_assertions::assert_not_impl_any!(crate::Union: Drop);
    assert!(::core::mem::offset_of!(crate::Union, i) == 0);
    assert!(::core::mem::offset_of!(crate::Union, f) == 0);
    static_assertions::assert_impl_all!(::ffi_11::c_int: Copy);
    static_assertions::assert_impl_all!(f32: Copy);
};
