// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use googletest::{expect_eq, expect_false, gtest};

#[gtest]
fn test_return_value() {
    use type_alias::return_underlying;
    use type_alias::Int;
    let i: Int = 42;
    expect_eq!(return_underlying(i), 42);
}

#[gtest]
fn test_return_alias() {
    use type_alias::return_alias;
    expect_eq!(return_alias(42), 42);
}

/// Vector aliases are not supported (yet???).
#[gtest]
fn test_vector_alias() {
    expect_false!(item_exists::type_exists!(type_alias::MyVector));
    expect_false!(item_exists::value_exists!(type_alias::VectorFunction));
}
