// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef CRUBIT_CMAKE_TEST_TRANSITIVE_DEPS_B_B_H_
#define CRUBIT_CMAKE_TEST_TRANSITIVE_DEPS_B_B_H_

#include "a.h"

struct B {
  A a;
};

#endif  // CRUBIT_CMAKE_TEST_TRANSITIVE_DEPS_B_B_H_
