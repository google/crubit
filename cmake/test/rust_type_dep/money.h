// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef CRUBIT_CMAKE_TEST_RUST_TYPE_DEP_MONEY_H_
#define CRUBIT_CMAKE_TEST_RUST_TYPE_DEP_MONEY_H_

#include "support/annotations_internal.h"

struct CRUBIT_INTERNAL_RUST_TYPE("::money_types::Cents") Cents {
  int value;
};

inline Cents MakeCents(int value) { return Cents{value}; }

#endif  // CRUBIT_CMAKE_TEST_RUST_TYPE_DEP_MONEY_H_
