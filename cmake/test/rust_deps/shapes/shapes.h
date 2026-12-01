// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef CRUBIT_CMAKE_TEST_RUST_DEPS_SHAPES_SHAPES_H_
#define CRUBIT_CMAKE_TEST_RUST_DEPS_SHAPES_SHAPES_H_

struct Square {
  int side;
};

namespace shapes::detail {
inline int Area(Square square) { return square.side * square.side; }
}  // namespace shapes::detail

#endif  // CRUBIT_CMAKE_TEST_RUST_DEPS_SHAPES_SHAPES_H_
