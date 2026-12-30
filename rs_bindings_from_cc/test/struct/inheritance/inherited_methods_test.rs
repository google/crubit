// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use googletest::{expect_eq, expect_true, gtest};
use inherited_methods::{
    hidden_friend, same_name_as_friend_of_derived, Base, BlockedLeaf, Derived, HidingLeaf,
    TemplateHidingLeaf,
};

#[gtest]
fn test_inherits_has_bindings() {
    let _base = Base::default();
    let _derived = Derived::default();
    expect_true!(_base.has_bindings());
    expect_true!(_derived.has_bindings());
}

/// Static member functions have no `this` parameter, so a parameter naming the
/// base class stays a base-class parameter even when the function is reached
/// through the derived class. This mirrors C++, where `Derived::f(Base*)` can
/// be called with a pointer to either `Base` or `Derived`.
#[gtest]
fn test_inherited_static_methods_take_base_arguments() {
    let mut base = Base::default();
    let mut derived = Derived::default();

    Derived::static_no_params();

    // Both a `Base` and an upcast `Derived` are accepted, just as in C++.
    unsafe {
        Derived::static_ptr_param(&raw mut base);
        Derived::static_two_ptr_params(&raw mut base, &raw mut base);
        assert_eq!(Derived::static_ptr_return(&raw mut base), &raw mut base);

        let derived_as_base: *mut Base = oops::RawUpcast::<*mut Base>::raw_upcast(&raw mut derived);
        Derived::static_ptr_param(derived_as_base);
    }

    Derived::static_ref_param(&base);
    Derived::static_value_param(base);
}

#[gtest]
fn test_hidden_friend_of_base_is_generated_once() {
    expect_eq!(hidden_friend(&Base::default()), 42);
}

#[gtest]
fn test_hidden_friend_of_derived_does_not_hide_inherited_method() {
    let derived = Derived::default();
    expect_eq!(derived.same_name_as_friend_of_derived(), 1);
    expect_eq!(same_name_as_friend_of_derived(&derived), 2);
}

#[gtest]
fn test_inherited_methods_respect_name_hiding() {
    // `HidingMiddle::Value` hides `HiddenBase::Value` and is inherited by `HidingLeaf`.
    expect_eq!(HidingLeaf::Value(), 2);
    expect_eq!(HidingLeaf::Unhidden(), 10);

    // Unhidden base methods are still inherited even when another method is hidden
    // by a non-upcastable or template-specialization intermediate base.
    expect_eq!(BlockedLeaf::Unhidden(), 10);
    expect_eq!(TemplateHidingLeaf::Unhidden(), 10);
}
