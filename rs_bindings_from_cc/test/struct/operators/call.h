// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
#ifndef THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_STRUCT_OPERATORS_CALL_H_
#define THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_STRUCT_OPERATORS_CALL_H_

#include "support/annotations.h"

struct Callable final {
  int value = 0;

  int operator()(int x) const { return value + x; }

  int operator()(int x) {
    value += x;
    return value;
  }

  CRUBIT_RUST_NAME("call_pair")
  int operator()(int x, int y) const { return value + x + y; }
};

struct NonUnpinCallable final {
  int value = 0;

  ~NonUnpinCallable() {}

  int operator()(int x) const { return value + x; }

  int operator()(int x) {
    value += x;
    return value;
  }
};

template <typename... Args>
struct [[clang::annotate("crubit_always_instantiate")]] VariadicCallable final {
  int operator()(Args... args) const { return sizeof...(args); }
};

// Regression test: the pack elements are pointers, so the expanded parameters
// must still get distinct names.
using PointerArgsCallable = VariadicCallable<int, int*, bool*>;

#endif  // THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_STRUCT_OPERATORS_CALL_H_
