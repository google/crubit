// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use googletest::prelude::*;
use oops::Upcast as _;
use template_base::base::TimeTicks;
use template_base::{
    AnnotatedDerivedInt, Bar, DerivedFromPair, DerivedFromVector, EarlyBaseAlias, EarlyDerived,
    Foo, FwdSpecDerived, Leaf,
};

#[gtest]
fn test_crtp_inherited_methods() {
    let mut foo = Foo::default();
    expect_eq!(foo.InheritedMethod(), 42);
    expect_eq!(foo.ConstrainedSatisfied(), 43);

    foo.AddValue(8);
    expect_eq!(foo.InheritedMethod(), 50);

    let made = Foo::Make(123);
    expect_eq!(made.InheritedMethod(), 123);
    expect_eq!(made.ConstrainedSatisfied(), 124);
}

#[gtest]
fn test_concrete_template_base() {
    let bar = Bar::default();
    expect_eq!(bar.GetDefault(), 0);
    expect_eq!(bar.DoubleValue(21), 42);
}

#[gtest]
fn test_multilevel_template_inheritance() {
    let leaf = Leaf::default();
    expect_eq!(leaf.GrandMethod(), 100);
    expect_eq!(leaf.OuterMethod(), 200);
    expect_eq!(leaf.MiddleMethod(), 300);
}

#[gtest]
fn test_namespaced_crtp_base() {
    let empty = TimeTicks::default();
    expect_true!(empty.is_null());

    let non_empty = TimeTicks::FromInternalValue(10);
    expect_false!(non_empty.is_null());
}

#[gtest]
fn test_early_alias_before_derived() {
    let derived = EarlyDerived::default();
    expect_eq!(derived.EarlyMethod(), 77);

    let base: &EarlyBaseAlias = derived.upcast();
    expect_eq!(base.EarlyMethod(), 77);
}

#[gtest]
fn test_annotated_derived_template() {
    let derived = AnnotatedDerivedInt::default();
    expect_eq!(derived.DerivedMethod(), 456);
    expect_eq!(derived.BaseMethod(), 123);
}

#[gtest]
fn test_forward_declared_explicit_specialization_base() {
    let derived = FwdSpecDerived::default();
    expect_eq!(derived.GetFwdValue(), 9);
}

#[gtest]
fn test_bridged_and_uniform_repr_std_bases_compile() {
    let _pair_derived = DerivedFromPair::default();
    let _vec_derived = DerivedFromVector::default();
}
