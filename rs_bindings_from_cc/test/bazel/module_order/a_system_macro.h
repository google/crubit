// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_BAZEL_MODULE_ORDER_A_SYSTEM_MACRO_H_
#define THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_BAZEL_MODULE_ORDER_A_SYSTEM_MACRO_H_

// Defined as 2 in `b_system_macro.h`. Since these are system headers,
// Clang doesn't report the macro as ambiguous.

// When the header is compiled on its own (e.g. by `parse_headers`), it is the
// main file, where the pragma has no effect.
#pragma clang diagnostic push
#if __has_warning("-Wpragma-system-header-outside-header")
#pragma clang diagnostic ignored "-Wpragma-system-header-outside-header"
#endif
#pragma GCC system_header
#pragma clang diagnostic pop

#define SYSTEM_MACRO_WITH_DIFFERENT_DEFINITIONS 1

#endif  // THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_BAZEL_MODULE_ORDER_A_SYSTEM_MACRO_H_
