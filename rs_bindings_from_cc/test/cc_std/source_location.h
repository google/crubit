// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef CRUBIT_RS_BINDINGS_FROM_CC_TEST_CC_STD_SOURCE_LOCATION_H_
#define CRUBIT_RS_BINDINGS_FROM_CC_TEST_CC_STD_SOURCE_LOCATION_H_

#include <source_location>  // NOLINT(build/c++20)

inline void TakesSourceLocation(std::source_location loc) { (void)loc; }
inline const std::source_location* ReturnsSourceLocationPtr() {
  return nullptr;
}
inline int BoundAlongsideSourceLocation() { return 42; }

#endif  // CRUBIT_RS_BINDINGS_FROM_CC_TEST_CC_STD_SOURCE_LOCATION_H_
