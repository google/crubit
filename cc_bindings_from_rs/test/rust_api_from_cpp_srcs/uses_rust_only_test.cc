// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#include "cc_bindings_from_rs/test/rust_api_from_cpp_srcs/uses_rust_only.h"

#include "gtest/gtest.h"
#include "cc_bindings_from_rs/test/rust_api_from_cpp_srcs/uses_reexported.h"

namespace {

// The header compiles, although `uses_rust_only` names `RustOnly`, which C++
// cannot name, and the items that do not name it have bindings.
TEST(RustApiFromCppSrcsTest, ItemsWithoutRustOnlyTypesGetBindings) {
  uses_rust_only::Local local = {.value = 7};
  EXPECT_EQ(uses_rust_only::local_value(local), 7);
}

// The same, for a crate that names `RustOnly` through a re-export, and does
// not depend on its `rust_api_from_cpp` crate directly.
TEST(RustApiFromCppSrcsTest, ItemsWithoutReexportedRustOnlyTypesGetBindings) {
  uses_reexported::Reexported reexported = {.value = 8};
  EXPECT_EQ(uses_reexported::reexported_value(reexported), 8);
}

}  // namespace
