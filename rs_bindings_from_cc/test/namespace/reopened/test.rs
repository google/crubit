// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use googletest::{expect_eq, expect_false, gtest};
use item_exists::value_exists;
use reopened_namespace::foo;

#[gtest]
fn test_not_present() {
    expect_false!(value_exists!(foo::FunctionUsesNamespaceType));
}

#[gtest]
fn test_reopened_namespace() {
    expect_eq!(42, foo::Returns42());
}
