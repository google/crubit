// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use googletest::prelude::*;
use item_exists::{type_exists, value_exists};

#[gtest]
fn test_source_location_not_bound() {
    expect_false!(type_exists!(cc_std::std::source_location));
    expect_false!(value_exists!(source_location::TakesSourceLocation));
    expect_false!(value_exists!(source_location::ReturnsSourceLocationPtr));
    expect_eq!(source_location::BoundAlongsideSourceLocation(), 42);
}
