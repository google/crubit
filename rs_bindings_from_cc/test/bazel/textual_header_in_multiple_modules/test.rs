// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// The main thing this test checks is that `lib`'s bindings compile at all: if a
// declaration from `fwd.h` were bound twice, rustc would reject the crate with
// E0428 ("the name `...` is defined multiple times").

use googletest::{expect_eq, expect_pred, gtest};
use item_exists::type_exists;

#[gtest]
fn test_textual_header_items_are_bound() {
    expect_pred!(type_exists!(lib::fwd_ns::OnlyDeclared));
    expect_pred!(type_exists!(lib::fwd_ns::Defined));
}

#[gtest]
fn test_textual_header_items_are_usable() {
    let defined: lib::fwd_ns::Defined = Default::default();
    expect_eq!(lib::lib_ns::LibValue(&defined), 4);
}
