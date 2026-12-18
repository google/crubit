// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use googletest::{expect_true, gtest};
use item_exists::type_exists;

#[gtest]
fn test_map_cc_library_named_core() {
    expect_true!(type_exists!(core_cpp_reserved_target_name::StructInCore));
}
