// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#include "cc_bindings_from_rs/test/attribute/cpp_name.h"

#include <type_traits>
#include <utility>

#include "gtest/gtest.h"

namespace crubit {
namespace {

TEST(CppNameTest, RenameStruct) {
  cpp_name::Replaced replaced = cpp_name::Replaced::create();
  EXPECT_EQ(replaced.x, 42);
}

TEST(CppNameTest, RenameConst) {
  static_assert(cpp_name::kTopLevel == 42);
  static_assert(cpp_name::Replaced::kAssoc == 7);
  static_assert(cpp_name::Replaced::kDefault.x == 42);
  static_assert(static_cast<int>(cpp_name::Color::kRed) == 1);
  EXPECT_EQ(cpp_name::kTopLevel, 42);
  EXPECT_EQ(cpp_name::Replaced::kAssoc, 7);
  EXPECT_EQ(cpp_name::Replaced::kDefault.x, 42);
  EXPECT_EQ(static_cast<int>(cpp_name::Color::kRed), 1);
}

}  // namespace
}  // namespace crubit