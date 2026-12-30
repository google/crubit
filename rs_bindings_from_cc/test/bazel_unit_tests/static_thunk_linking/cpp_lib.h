// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_BAZEL_UNIT_TESTS_STATIC_THUNK_LINKING_CPP_LIB_H_
#define THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_BAZEL_UNIT_TESTS_STATIC_THUNK_LINKING_CPP_LIB_H_

#include "support/rs_std/dyn_callable.h"

int AddOutOfLine(int a, int b);

inline int MultiplyInline(int a, int b) { return a * b; }

int MapIntCallback(rs::DynCallable<int(int) const> f, int x);

#endif  // THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_BAZEL_UNIT_TESTS_STATIC_THUNK_LINKING_CPP_LIB_H_
