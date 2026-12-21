// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

//! `cpp_coerce()` must not change a lifetime (b/377518395): `unsafe_define!` gives no `CppType`
//! impl to a type that mentions a lifetime, so such a type has no `cpp_coerce()`. Each negative
//! assertion below has a positive control: the same shape with a lifetime-free type, defined by the
//! same macro, which still coerces.
#![feature(unsized_const_params, adt_const_params)]
#![allow(incomplete_features)]

use cref::CRef;
use forward_declare::internal::CppType;
use forward_declare::CppCoerce;
use googletest::gtest;
use static_assertions::{assert_impl_all, assert_not_impl_any};

pub struct View<'a>(&'a i32);
forward_declare::unsafe_define!(forward_declare::symbol!("View"), crate::View<'_>);
forward_declare::forward_declare!(pub ViewFwd = forward_declare::symbol!("View"));

pub struct Outer<T>(T);
forward_declare::unsafe_define!(
    forward_declare::symbol!("Outer"),
    crate::Outer<[(crate::View<'_>,); 1]>
);

// Controls: the same shapes without a lifetime.
pub struct Plain(i32);
forward_declare::unsafe_define!(forward_declare::symbol!("Plain"), crate::Plain);
forward_declare::forward_declare!(pub PlainFwd = forward_declare::symbol!("Plain"));

pub struct PlainOuter<T>(T);
forward_declare::unsafe_define!(
    forward_declare::symbol!("PlainOuter"),
    crate::PlainOuter<[(crate::Plain,); 1]>
);

// By value: `View<'a>` can't become a `View<'static>`.
assert_impl_all!(Plain: CppType, CppCoerce<Plain>);
assert_not_impl_any!(View<'static>: CppType, CppCoerce<View<'static>>);

// By reference: `&View<'a>` can't become a `&View<'static>`, nor a reference to the forward
// declaration (from which it could be turned back into any `&View<'_>`).
assert_impl_all!(&'static Plain: CppType, CppCoerce<&'static Plain>, CppCoerce<&'static PlainFwd>);
assert_not_impl_any!(
    &'static View<'static>: CppType,
    CppCoerce<&'static View<'static>>,
    CppCoerce<&'static ViewFwd>
);

// From a handle to a forward declaration: a `CRef<ViewFwd>` can't become a `CRef<View<'static>>`.
assert_impl_all!(CRef<'static, PlainFwd>: CppCoerce<CRef<'static, Plain>>);
assert_not_impl_any!(CRef<'static, ViewFwd>: CppCoerce<CRef<'static, View<'static>>>);

// With the lifetime nested inside the type.
assert_impl_all!(PlainOuter<[(Plain,); 1]>: CppType, CppCoerce<PlainOuter<[(Plain,); 1]>>);
assert_not_impl_any!(
    Outer<[(View<'static>,); 1]>: CppType,
    CppCoerce<Outer<[(View<'static>,); 1]>>
);

/// The controls also coerce at run time, to the same address.
#[gtest]
fn test_lifetime_free_type_still_coerces() {
    let plain = Plain(42);
    let fwd: &PlainFwd = (&plain).cpp_coerce();
    let back: &Plain = fwd.cpp_coerce();
    assert_eq!(back.0, 42);
    assert!(std::ptr::eq(back, &plain));
}
