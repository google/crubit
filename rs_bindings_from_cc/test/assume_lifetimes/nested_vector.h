// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_ASSUME_LIFETIMES_NESTED_VECTOR_H_
#define THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_ASSUME_LIFETIMES_NESTED_VECTOR_H_

#include <string_view>
#include <vector>

#include "absl/types/span.h"
#include "support/lifetime_annotations.h"

// Vectors of vectors of types with lifetimes instantiate
// `__wrap_iter<const std::vector<T>*>`, whose `operator[]` returns a reference
// to an element type that only carries a lifetime once the function's
// lifetimes are assumed. The bindings must still compile.

std::vector<std::vector<std::string_view>> NestedStringViews();
std::vector<std::vector<absl::Span<const int>>> NestedSpans();

struct $lifetime_params("a") IntRef final {
  const int* $a p;
};
std::vector<std::vector<IntRef>> NestedIntRefs();

#endif  // THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_ASSUME_LIFETIMES_NESTED_VECTOR_H_
