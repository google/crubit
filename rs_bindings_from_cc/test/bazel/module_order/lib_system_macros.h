// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_BAZEL_MODULE_ORDER_LIB_SYSTEM_MACROS_H_
#define THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_BAZEL_MODULE_ORDER_LIB_SYSTEM_MACROS_H_

// Loads `a_system_macro.h` and `b_system_macro.h` from the precompiled modules
// of `:shared_a` and `:shared_b`, through those of `:a` and `:b`.
#include "rs_bindings_from_cc/test/bazel/module_order/a.h"  // IWYU pragma: keep
#include "rs_bindings_from_cc/test/bazel/module_order/b.h"  // IWYU pragma: keep

#endif  // THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_BAZEL_MODULE_ORDER_LIB_SYSTEM_MACROS_H_
