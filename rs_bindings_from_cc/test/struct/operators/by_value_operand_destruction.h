// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef CRUBIT_RS_BINDINGS_FROM_CC_TEST_STRUCT_OPERATORS_BY_VALUE_OPERAND_DESTRUCTION_H_
#define CRUBIT_RS_BINDINGS_FROM_CC_TEST_STRUCT_OPERATORS_BY_VALUE_OPERAND_DESTRUCTION_H_

#include <compare>

// A trivially relocatable (and so `Unpin`) record with a destructor, which
// counts how many instances are alive. The Rust comparison traits take their
// operands by reference, so comparing instances with operators that take them
// by value clones them into the call. Every clone must be destroyed exactly
// once, so that the count stays accurate.
struct [[clang::trivial_abi]] Counted final {
  explicit Counted(int i) : i(i) { ++live_count; }
  Counted(const Counted& other) : i(other.i) { ++live_count; }
  Counted(Counted&& other) : i(other.i) { ++live_count; }
  Counted& operator=(const Counted&) = default;
  Counted& operator=(Counted&&) = default;
  ~Counted() { --live_count; }

  static int LiveCount() { return live_count; }

  friend bool operator==(Counted lhs, Counted rhs) { return lhs.i == rhs.i; }
  friend std::strong_ordering operator<=>(Counted lhs, Counted rhs) {
    return lhs.i <=> rhs.i;
  }

  // Comparisons with an `int` on either side.
  friend bool operator==(Counted lhs, int rhs) { return lhs.i == rhs; }
  friend std::strong_ordering operator<=>(Counted lhs, int rhs) {
    return lhs.i <=> rhs;
  }
  friend bool operator==(int lhs, Counted rhs) { return lhs == rhs.i; }
  friend std::strong_ordering operator<=>(int lhs, Counted rhs) {
    return lhs <=> rhs.i;
  }

  int i;

 private:
  static inline int live_count = 0;
};

// Like `Counted`, but compared with `operator<` rather than `operator<=>`, so
// its `partial_cmp` is synthesized from several calls to `operator<` and
// `operator==`.
struct [[clang::trivial_abi]] CountedLessThan final {
  explicit CountedLessThan(int i) : i(i) { ++live_count; }
  CountedLessThan(const CountedLessThan& other) : i(other.i) { ++live_count; }
  CountedLessThan(CountedLessThan&& other) : i(other.i) { ++live_count; }
  CountedLessThan& operator=(const CountedLessThan&) = default;
  CountedLessThan& operator=(CountedLessThan&&) = default;
  ~CountedLessThan() { --live_count; }

  static int LiveCount() { return live_count; }

  friend bool operator==(CountedLessThan lhs, CountedLessThan rhs) {
    return lhs.i == rhs.i;
  }
  friend bool operator<(CountedLessThan lhs, CountedLessThan rhs) {
    return lhs.i < rhs.i;
  }

  int i;

 private:
  static inline int live_count = 0;
};

#endif  // CRUBIT_RS_BINDINGS_FROM_CC_TEST_STRUCT_OPERATORS_BY_VALUE_OPERAND_DESTRUCTION_H_
