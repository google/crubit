// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef CRUBIT_RS_BINDINGS_FROM_CC_TEST_STRUCT_OPERATORS_PRIMITIVE_COMPARISONS_H_
#define CRUBIT_RS_BINDINGS_FROM_CC_TEST_STRUCT_OPERATORS_PRIMITIVE_COMPARISONS_H_

#include <compare>

// `operator==` with an `int` right-hand side, taken by value. Should generate
// `impl PartialEq<c_int>`, but not `impl PartialEq` (with `Self`).
struct EqInt final {
  int i;

  bool operator==(int other) const { return i == other; }
};

// `operator==` with an `int` right-hand side taken by const reference, as a
// hidden friend.
struct EqIntByConstRef final {
  int i;

  // Intentionally testing an `int` taken by const reference.
  friend bool operator==(const EqIntByConstRef& lhs, const int& rhs) {
    return lhs.i == rhs;
  }
};

// Only `operator!=`. `impl PartialEq<c_int>` should negate it.
struct NeInt final {
  int i;

  bool operator!=(int other) const { return i != other; }
};

// Several primitive right-hand sides, and `Self`. Should generate one
// `impl PartialEq<...>` for each. `long` and `long long` are distinct types
// even where they have the same size, and so are `::ffi_11::c_long` and
// `::ffi_11::c_longlong` on every platform.
struct EqSeveralPrimitives final {
  int i;

  bool operator==(const EqSeveralPrimitives& other) const {
    return i == other.i;
  }
  // NOLINTNEXTLINE(google-runtime-int): intentionally testing `long`.
  bool operator==(long other) const { return i == other; }
  // NOLINTNEXTLINE(google-runtime-int): intentionally testing `long long`.
  bool operator==(long long other) const { return i == other; }
  bool operator==(double other) const { return i == other; }
  bool operator==(bool other) const { return (i != 0) == other; }
  bool operator==(char other) const { return i == other; }
};

// `operator<=>` and `operator==` with an `int` right-hand side. Should generate
// `impl PartialOrd<c_int>` and `impl PartialEq<c_int>`, but no `Eq` nor `Ord`,
// which only describe comparisons with `Self`.
struct SpaceshipInt final {
  int i;

  std::strong_ordering operator<=>(int other) const { return i <=> other; }
  bool operator==(int other) const { return i == other; }
};

// `operator<=>` with a `double` right-hand side returns
// `std::partial_ordering`, which is `unordered` for NaN.
struct SpaceshipDouble final {
  double d;

  std::partial_ordering operator<=>(double other) const { return d <=> other; }
  bool operator==(double other) const { return d == other; }
};

// `operator<=>` with an `int` right-hand side, but no matching `operator==`.
// `PartialOrd<c_int>` requires `PartialEq<c_int>`, so shouldn't generate
// either.
struct SpaceshipIntWithoutEq final {
  int i;

  std::strong_ordering operator<=>(int other) const { return i <=> other; }
};

// The relational operators don't support a right-hand side of a different type
// yet. Should only generate `impl PartialEq<c_int>`.
struct LessThanInt final {
  int i;

  bool operator==(int other) const { return i == other; }
  bool operator<(int other) const { return i < other; }
};

#endif  // CRUBIT_RS_BINDINGS_FROM_CC_TEST_STRUCT_OPERATORS_PRIMITIVE_COMPARISONS_H_
