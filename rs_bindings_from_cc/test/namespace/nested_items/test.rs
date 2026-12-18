// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use googletest::{expect_eq, gtest};
use nested_items::same::AFunction;

#[gtest]
fn test_a_function() {
    expect_eq!(42, AFunction());
}
