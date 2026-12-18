// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use googletest::prelude::*;
use item_exists::type_exists;

#[gtest]
fn test_forward_declarations_included_before_definition() {
    expect_true!(type_exists!(definition::A));
    expect_true!(type_exists!(definition::my_namespace::B));
}
