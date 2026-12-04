// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use callable_return::{
    IntView, IntViewSource, MakeIntGetter, MakeIntViewGetter, MakeIntViewReader,
    MakeNestedIntViewGetter, MakeViewOf,
};
use callable_return_without_assume_lifetimes::{
    MakeIntViewGetterWithoutAssumeLifetimes, MakeStringViewGetterWithoutAssumeLifetimes,
};
use googletest::prelude::*;

#[gtest]
fn test_make_int_view_getter() {
    // `MakeIntViewGetter` is `unsafe`: the views borrow from the callable's state, which their
    // `'static` lifetime does not express.
    // SAFETY: the view is only used while `getter` is alive.
    let getter = unsafe { MakeIntViewGetter() };
    let view = getter();
    expect_eq!(view.Get(), 42);
}

#[gtest]
fn test_make_nested_int_view_getter() {
    // SAFETY: the view is only used while `getter` is alive.
    let make_getter = unsafe { MakeNestedIntViewGetter() };
    let getter = make_getter();
    let view = getter();
    expect_eq!(view.Get(), 42);
}

#[gtest]
fn test_make_int_view_reader() {
    static VALUE: i32 = 7;
    let reader = MakeIntViewReader();
    expect_eq!(reader(IntView::from(&VALUE)), 7);
}

#[gtest]
fn test_make_int_getter() {
    let getter = MakeIntGetter();
    expect_eq!(getter(), 42);
}

#[gtest]
fn test_make_view_of() {
    static VALUE: i32 = 7;
    // SAFETY: the view borrows `VALUE`, which is static.
    let view_of = unsafe { MakeViewOf() };
    let view = view_of(&VALUE);
    expect_eq!(view.Get(), 7);
}

#[gtest]
fn test_int_view_source_getter() {
    let source = IntViewSource::from(42);
    // SAFETY: the view is only used while `source` is alive.
    let getter = unsafe { source.Getter() };
    let view = getter();
    expect_eq!(view.Get(), 42);
}

#[gtest]
fn test_make_int_view_getter_without_assume_lifetimes() {
    // `MakeIntViewGetterWithoutAssumeLifetimes` is `unsafe` even though its own target does not
    // use `assume_lifetimes`: `IntView` comes from a target that does.
    // SAFETY: the view is only used while `getter` is alive.
    let getter = unsafe { MakeIntViewGetterWithoutAssumeLifetimes() };
    let view = getter();
    expect_eq!(view.Get(), 42);
}

#[gtest]
fn test_make_string_view_getter_without_assume_lifetimes() {
    // `std::string_view` is not bound as `'static` here, so this function stays safe.
    let _getter = MakeStringViewGetterWithoutAssumeLifetimes();
}
