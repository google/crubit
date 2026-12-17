// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_BAZEL_TEXTUAL_HEADER_IN_MULTIPLE_MODULES_LIB_H_
#define THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_BAZEL_TEXTUAL_HEADER_IN_MULTIPLE_MODULES_LIB_H_

#include "rs_bindings_from_cc/test/bazel/textual_header_in_multiple_modules/fwd.h"
#include "rs_bindings_from_cc/test/bazel/textual_header_in_multiple_modules/session.h"

namespace lib_ns {

inline int LibValue(const fwd_ns::Defined& defined) {
  return defined.value + session_ns::SessionValue(nullptr);
}

}  // namespace lib_ns

#endif  // THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_BAZEL_TEXTUAL_HEADER_IN_MULTIPLE_MODULES_LIB_H_
