// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#include "gtest/gtest.h"
#include "rs_bindings_from_cc/test/bazel_unit_tests/static_thunk_linking/rust_bridge.h"

namespace {

TEST(StaticThunkLinkingTest, ComputeCallsOutOfLineInlineAndCallback) {
  // 3 + 4 = 7, 3 * 4 = 12, 3 + 10 = 13 -> 32.
  EXPECT_EQ(rust_bridge::compute(3, 4), 32);
}

}  // namespace
