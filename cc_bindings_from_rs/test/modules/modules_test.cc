// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#include "cc_bindings_from_rs/test/modules/modules.h"

#include <cstdint>
#include <type_traits>
#include <utility>

#include "gmock/gmock.h"
#include "gtest/gtest.h"

namespace crubit {
namespace {

TEST(ModulesTest, BasicModule) {
  ASSERT_EQ(123 + 456, modules::basic_module::add_i32(123, 456));
}

TEST(ModulesTest, DeprecatedModule) {
  ASSERT_EQ(123 + 456, modules::deprecated_module::add_i32(123, 456));
}

TEST(ModulesTest, ImplInSeparatePrivateModule) {
  namespace test = modules::impl_in_separate_private_module;
  test::Foo foo = test::Foo::create(123);
  ASSERT_EQ(123, test::Foo::into_i32(std::move(foo)));
}

TEST(ModulesTest, ConflictingNamesInDifferentRustNamespaces) {
  namespace test = modules::conflicting_names_in_different_rust_namespaces;
  EXPECT_EQ(42, test::naming_conflict());
  EXPECT_EQ(123, test::naming_conflict_::foo());
  static_assert(std::is_same_v<std::int32_t, test::naming_conflict_1>);
}

}  // namespace
}  // namespace crubit
