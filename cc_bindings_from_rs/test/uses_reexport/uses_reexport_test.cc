// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#include "cc_bindings_from_rs/test/uses_reexport/uses_reexport.h"

#include <type_traits>

#include "gtest/gtest.h"

namespace {

TEST(UsesReexportTest, GlobImports) {
  using namespace uses_reexport;
  EXPECT_EQ(f1(), 42);
  EXPECT_EQ(f2(), 43);
}

TEST(UsesReexportTest, PrivateModuleReexport) {
  using namespace uses_reexport;
  Foo foo = Foo::create();
  Bar bar = Foo::bar();
  (void)foo;
  (void)bar;
}

TEST(UsesReexportTest, NestedReexport) {
  using namespace uses_reexport;
  static_assert(sizeof(InnerX) == 4);
}

TEST(UsesReexportTest, AliasReexport) {
  using namespace uses_reexport;
  static_assert(sizeof(G) == 4);
  static_assert(std::is_same_v<G, test_mod::S>);
}

TEST(UsesReexportTest, ConstReexports) {
  static_assert(uses_reexport::C_PUB == 10);
  static_assert(uses_reexport::test_use_glob::C_PUB == 10);
  static_assert(uses_reexport::C_PRIV == 20);
  static_assert(uses_reexport::C_ALIAS == 30);
  static_assert(uses_reexport::test_mod::C_RENAMED == 30);
  static_assert(std::is_same_v<decltype(uses_reexport::C_ALIAS),
                               decltype(uses_reexport::test_mod::C_RENAMED)>);
  static_assert(uses_reexport::const_src::C_CROSS == 40);
  static_assert(uses_reexport::const_reexport::C_CROSS == 40);
  static_assert(uses_reexport::S_CONST_ALIAS.field == 7);
  static_assert(uses_reexport::test_mod::S_CONST.field == 7);
}

}  // namespace
