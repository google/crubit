// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_BAZEL_MODULE_ORDER_B_MACRO_H_
#define THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_BAZEL_MODULE_ORDER_B_MACRO_H_

// Also defined (identically) in `a_macro.h`. Crubit must bind it the same way
// regardless of the order in which the modules are loaded.
#define MACRO_WITH_IDENTICAL_DEFINITIONS 3

#endif  // THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_BAZEL_MODULE_ORDER_B_MACRO_H_
