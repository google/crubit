// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_BAZEL_TEXTUAL_HEADER_IN_MULTIPLE_MODULES_SESSION_H_
#define THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_BAZEL_TEXTUAL_HEADER_IN_MULTIPLE_MODULES_SESSION_H_

// `fwd.h` is a textual header of the targets that this header belongs to, so
// each of their precompiled modules gets its own copy of its declarations.
#include "rs_bindings_from_cc/test/bazel/textual_header_in_multiple_modules/fwd.h"

namespace session_ns {

inline int SessionValue(const fwd_ns::OnlyDeclared* only_declared) {
  return only_declared == nullptr ? 1 : 0;
}

}  // namespace session_ns

#endif  // THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_BAZEL_TEXTUAL_HEADER_IN_MULTIPLE_MODULES_SESSION_H_
