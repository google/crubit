// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use base_class_destructors::{
    AliasBaseDerived, AmbiguousBaseDerived, IndirectBaseDerived, IndirectPrivateVirtualBaseDerived,
    PrivateBaseDerived, PrivateBaseDerivedPinned, PrivateVirtualBaseDerived, ProtectedBaseDerived,
    ProtectedDtorBaseDerived, PublicBaseDerived, UnimportedTemplateBaseDerived,
    UnimportedUnsupportedBaseDerived,
};
use cc_std::std::shared_ptr;
use ctor::{emplace, CtorNew};
use googletest::{expect_eq, gtest};
use static_assertions::{assert_impl_all, assert_not_impl_any};

/// Asserts that a derived class correctly runs the destructor for its base class.
///
/// `Derived` must implement `CtorNew<(base_token, own_token)>`, where `base_token` is moved into a
/// field on the base class, and `own_token` is moved into a field on the derived class.
fn assert_destructor_runs<Derived>()
where
    Derived: CtorNew<(shared_ptr<i32>, shared_ptr<i32>), Error = ctor::Infallible>,
{
    let base_token = shared_ptr::new(1);
    let own_token = shared_ptr::new(2);
    {
        let _derived = emplace!(Derived::ctor_new((base_token.clone(), own_token.clone())));
        expect_eq!(shared_ptr::use_count(&base_token), 2);
        expect_eq!(shared_ptr::use_count(&own_token), 2);
    }
    expect_eq!(shared_ptr::use_count(&base_token), 1);
    expect_eq!(shared_ptr::use_count(&own_token), 1);
}

#[gtest]
fn test_private_base_destructor_runs_unpin() {
    assert_impl_all!(PrivateBaseDerived: Unpin, Drop);
    assert_destructor_runs::<PrivateBaseDerived>();
}

#[gtest]
fn test_private_base_destructor_runs_pinned() {
    assert_not_impl_any!(PrivateBaseDerivedPinned: Unpin);
    assert_impl_all!(PrivateBaseDerivedPinned: ctor::PinnedDrop);
    assert_destructor_runs::<PrivateBaseDerivedPinned>();
}

#[gtest]
fn test_protected_base_destructor_runs() {
    assert_impl_all!(ProtectedBaseDerived: Unpin, Drop);
    assert_destructor_runs::<ProtectedBaseDerived>();
}

#[gtest]
fn test_public_base_destructor_runs() {
    assert_impl_all!(PublicBaseDerived: Unpin, Drop);
    assert_destructor_runs::<PublicBaseDerived>();
}

#[gtest]
fn test_alias_base_destructor_runs() {
    assert_impl_all!(AliasBaseDerived: Unpin, Drop);
    assert_destructor_runs::<AliasBaseDerived>();
}

#[gtest]
fn test_indirect_base_destructor_runs() {
    assert_impl_all!(IndirectBaseDerived: Unpin, Drop);
    assert_destructor_runs::<IndirectBaseDerived>();
}

#[gtest]
fn test_unimported_template_base_destructor_runs() {
    assert_impl_all!(UnimportedTemplateBaseDerived: Unpin, Drop);
    assert_destructor_runs::<UnimportedTemplateBaseDerived>();
}

#[gtest]
fn test_unimported_unsupported_base_destructor_runs() {
    assert_impl_all!(UnimportedUnsupportedBaseDerived: Unpin, Drop);
    assert_destructor_runs::<UnimportedUnsupportedBaseDerived>();
}

#[gtest]
fn test_ambiguous_base_destructor_runs() {
    assert_impl_all!(AmbiguousBaseDerived: Unpin, Drop);
    let base_token1 = shared_ptr::new(1);
    let base_token2 = shared_ptr::new(2);
    let own_token = shared_ptr::new(3);
    {
        let derived = AmbiguousBaseDerived::from((
            base_token1.clone(),
            base_token2.clone(),
            own_token.clone(),
        ));
        expect_eq!(shared_ptr::use_count(&base_token1), 2);
        expect_eq!(shared_ptr::use_count(&base_token2), 2);
        expect_eq!(shared_ptr::use_count(&own_token), 2);
        drop(derived);
    }
    expect_eq!(shared_ptr::use_count(&base_token1), 1);
    expect_eq!(shared_ptr::use_count(&base_token2), 1);
    expect_eq!(shared_ptr::use_count(&own_token), 1);
}

#[gtest]
fn test_protected_dtor_base_destructor_runs() {
    assert_impl_all!(ProtectedDtorBaseDerived: Unpin, Drop);
    assert_destructor_runs::<ProtectedDtorBaseDerived>();
}

#[gtest]
fn test_private_virtual_base_destructor_runs() {
    assert_not_impl_any!(PrivateVirtualBaseDerived: Unpin);
    assert_impl_all!(PrivateVirtualBaseDerived: ctor::PinnedDrop);
    assert_destructor_runs::<PrivateVirtualBaseDerived>();
}

#[gtest]
fn test_indirect_private_virtual_base_destructor_runs() {
    assert_not_impl_any!(IndirectPrivateVirtualBaseDerived: Unpin);
    assert_impl_all!(IndirectPrivateVirtualBaseDerived: ctor::PinnedDrop);
    assert_destructor_runs::<IndirectPrivateVirtualBaseDerived>();
}
