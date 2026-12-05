// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#include "cpp_lib/cpp_lib.h"

#include <cstdint>
#include <string>

#include "absl/time/time.h"
#include "re2/re2.h"

int64_t Add(int64_t left, int64_t right) { return left + right; }

void Counter::Increment(int64_t delta) { value += delta; }

int64_t Counter::Value() const { return value; }

std::string Greet(std::string name) { return "Hello, " + name + "!"; }

absl::Time AddMinutes(absl::Time time, int64_t minutes) {
  return time + absl::Minutes(minutes);
}

bool FullMatch(const re2::RE2& pattern, std::string text) {
  return re2::RE2::FullMatch(text, pattern);
}
