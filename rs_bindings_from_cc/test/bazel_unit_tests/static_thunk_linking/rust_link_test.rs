// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use googletest::prelude::*;

#[gtest]
fn test_calls_out_of_line_inline_and_callback() {
    expect_that!(cpp_lib::AddOutOfLine(3, 4), eq(7));
    expect_that!(cpp_lib::MultiplyInline(3, 4), eq(12));
    expect_that!(cpp_lib::MapIntCallback(Box::new(|x| x + 10), 3), eq(13));
}
