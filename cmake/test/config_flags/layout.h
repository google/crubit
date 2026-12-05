// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef CRUBIT_CMAKE_TEST_CONFIG_FLAGS_LAYOUT_H_
#define CRUBIT_CMAKE_TEST_CONFIG_FLAGS_LAYOUT_H_

struct Layout {
  int x;
#ifndef NDEBUG
  int debug_only[4];
#endif
};

// sizeof(Layout), as compiled into the C++ library.
int LayoutSize();

#endif  // CRUBIT_CMAKE_TEST_CONFIG_FLAGS_LAYOUT_H_
