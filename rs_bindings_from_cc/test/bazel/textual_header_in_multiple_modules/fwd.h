// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_BAZEL_TEXTUAL_HEADER_IN_MULTIPLE_MODULES_FWD_H_
#define THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_BAZEL_TEXTUAL_HEADER_IN_MULTIPLE_MODULES_FWD_H_

namespace fwd_ns {

// Declared here, and never defined.
class OnlyDeclared;

// Defined here.
struct Defined final {
  int value = 3;
};

}  // namespace fwd_ns

#endif  // THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_BAZEL_TEXTUAL_HEADER_IN_MULTIPLE_MODULES_FWD_H_
