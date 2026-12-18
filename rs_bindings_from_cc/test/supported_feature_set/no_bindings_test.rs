// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use googletest::{expect_false, gtest};
use item_exists::{type_exists, value_exists};
use no_bindings::crubit::no_bindings;

#[gtest]
fn test_unknown_attr_alias() {
    expect_false!(type_exists!(no_bindings::UnknownAttrAlias));
}

// vectorcall attribute is outright ignored on e.g. ARM -- so on that platform,
// this isn't actually a different calling convention, and we'd expect bindings
// to exist after all.
#[cfg(target_arch = "x86_64")]
#[gtest]
fn test_vectorcall() {
    expect_false!(value_exists!(no_bindings::crubit_vectorcall));
}

#[gtest]
fn test_noreturn() {
    expect_false!(value_exists!(no_bindings::crubit_noreturn));
}

#[gtest]
fn test_unknown_function_attribute() {
    expect_false!(value_exists!(no_bindings::crubit_unknown_function_attribute));
}

#[gtest]
fn test_enable_if() {
    expect_false!(value_exists!(no_bindings::crubit_enable_if));
}

#[gtest]
fn test_unknown_attr_struct() {
    expect_false!(type_exists!(no_bindings::UnknownAttrStruct));
}

#[gtest]
fn test_unknown_attr_enum() {
    expect_false!(type_exists!(no_bindings::UnknownAttrEnum));
}

#[gtest]
fn test_templates() {
    expect_false!(type_exists!(no_bindings::TemplatedStruct));
}

/// Function pointers, like most supported types, are only supported if their
/// type dependencies are.
#[gtest]
fn test_function_pointers() {
    expect_false!(value_exists!(no_bindings::crubit_invoke_callback));
}

#[gtest]
fn test_type_attributes() {
    expect_false!(type_exists!(no_bindings::UnknownTypeAttribute));
    expect_false!(value_exists!(no_bindings::crubit_unknown_type_attribute));
}

#[gtest]
fn test_incomplete_type() {
    expect_false!(value_exists!(no_bindings::crubit_incomplete_type));
}

#[gtest]
fn test_std_set() {
    expect_false!(value_exists!(no_bindings::UseSetByValue));
}

#[gtest]
fn test_consteval() {
    expect_false!(value_exists!(no_bindings::consteval_add));
}

#[gtest]
fn test_variadic() {
    expect_false!(value_exists!(no_bindings::variadic_function));
}
