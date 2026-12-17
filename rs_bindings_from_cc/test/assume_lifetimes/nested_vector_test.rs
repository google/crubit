// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use googletest::prelude::*;

#[gtest]
fn nested_string_views() {
    let v = nested_vector::NestedStringViews();
    expect_eq!(v.len(), 2);
    expect_eq!(v[0].len(), 2);
    expect_eq!(v[1].len(), 0);
}

#[gtest]
fn nested_spans() {
    let v = nested_vector::NestedSpans();
    expect_eq!(v.len(), 1);
    expect_eq!(v[0].len(), 1);
}

#[gtest]
fn nested_int_refs() {
    let v = nested_vector::NestedIntRefs();
    expect_eq!(v.len(), 2);
    expect_eq!(v[1].len(), 2);
}
