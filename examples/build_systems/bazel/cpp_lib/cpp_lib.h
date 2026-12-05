// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef THIRD_PARTY_CRUBIT_EXAMPLES_BUILD_SYSTEMS_BAZEL_CPP_LIB_CPP_LIB_H_
#define THIRD_PARTY_CRUBIT_EXAMPLES_BUILD_SYSTEMS_BAZEL_CPP_LIB_CPP_LIB_H_

#include <cstdint>
#include <string>

#include "absl/time/time.h"
#include "re2/re2.h"

int64_t Add(int64_t left, int64_t right);

struct Counter {
  int64_t value;

  void Increment(int64_t delta);
  int64_t Value() const;
};

std::string Greet(std::string name);

// Advances `time` by `minutes`, demonstrating passing and returning types from
// an unmodified third-party C++ dependency (`abseil-cpp`).
absl::Time AddMinutes(absl::Time time, int64_t minutes);

// Checks whether `text` fully matches `pattern`, demonstrating passing a
// non-movable (`!Unpin`) third-party C++ object (`re2::RE2`) from Rust to C++.
bool FullMatch(const re2::RE2& pattern, std::string text);

#endif  // THIRD_PARTY_CRUBIT_EXAMPLES_BUILD_SYSTEMS_BAZEL_CPP_LIB_CPP_LIB_H_
