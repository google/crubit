// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef CRUBIT_CMAKE_TEST_RUST_DEPS_OTHER_OTHER_H_
#define CRUBIT_CMAKE_TEST_RUST_DEPS_OTHER_OTHER_H_

// Inline, so that Rust calls it through a thunk.
inline int OtherValue() { return 5; }

#endif  // CRUBIT_CMAKE_TEST_RUST_DEPS_OTHER_OTHER_H_
