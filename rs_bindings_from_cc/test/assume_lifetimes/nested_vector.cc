// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#include "rs_bindings_from_cc/test/assume_lifetimes/nested_vector.h"

#include <string_view>
#include <vector>

#include "absl/types/span.h"

std::vector<std::vector<std::string_view>> NestedStringViews() {
  return {{"a", "bc"}, {}};
}

std::vector<std::vector<absl::Span<const int>>> NestedSpans() {
  static constexpr int kInts[] = {1, 2, 3};
  return {{absl::Span<const int>(kInts)}};
}

std::vector<std::vector<IntRef>> NestedIntRefs() {
  static constexpr int kInt = 7;
  return {{IntRef{&kInt}}, {IntRef{&kInt}, IntRef{&kInt}}};
}
