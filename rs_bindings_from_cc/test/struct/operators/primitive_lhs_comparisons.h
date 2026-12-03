// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef CRUBIT_RS_BINDINGS_FROM_CC_TEST_STRUCT_OPERATORS_PRIMITIVE_LHS_COMPARISONS_H_
#define CRUBIT_RS_BINDINGS_FROM_CC_TEST_STRUCT_OPERATORS_PRIMITIVE_LHS_COMPARISONS_H_

#include <compare>

// `int` on the left-hand side, the record on the right. Should generate
// `impl PartialEq<IntOnLeft>` and `impl PartialOrd<IntOnLeft>` for `c_int`
// (which the orphan rules allow, since `IntOnLeft` is local), and nothing for
// `IntOnLeft` itself.
struct IntOnLeft final {
  int i;
};
inline bool operator==(int lhs, const IntOnLeft& rhs) { return lhs == rhs.i; }
inline std::strong_ordering operator<=>(int lhs, const IntOnLeft& rhs) {
  return lhs <=> rhs.i;
}

// `double` on the left-hand side, taken by const reference, with only
// `operator!=`. Should generate `impl PartialEq<DoubleOnLeft>` for `f64`, which
// negates it.
struct DoubleOnLeft final {
  double d;
};
// Intentionally testing a `double` taken by const reference.
inline bool operator!=(const double& lhs, DoubleOnLeft rhs) {
  return lhs != rhs.d;
}

// Several primitive left-hand sides for the same record. Should generate one
// `impl PartialEq<SeveralOnLeft>` for each of `c_int`, `f64`, and `c_char`, and
// one `impl PartialOrd<SeveralOnLeft>` for each of `c_int` and `f64`.
struct SeveralOnLeft final {
  int i;
};
inline bool operator==(int lhs, const SeveralOnLeft& rhs) {
  return lhs == rhs.i;
}
inline bool operator==(double lhs, const SeveralOnLeft& rhs) {
  return lhs == rhs.i;
}
inline bool operator==(char lhs, const SeveralOnLeft& rhs) {
  return lhs == rhs.i;
}
inline std::strong_ordering operator<=>(int lhs, const SeveralOnLeft& rhs) {
  return lhs <=> rhs.i;
}
inline std::partial_ordering operator<=>(double lhs, const SeveralOnLeft& rhs) {
  return lhs <=> rhs.i;
}

// Comparisons with an `int` on either side of the same record. The members
// should generate `impl PartialEq<c_int>` and `impl PartialOrd<c_int>` for
// `BothSides`, and the free functions should generate
// `impl PartialEq<BothSides>` and `impl PartialOrd<BothSides>` for `c_int`. The
// free functions are deliberately inconsistent with the members (off by one),
// so that the test can tell which operator is called.
struct BothSides final {
  int i;

  bool operator==(int other) const { return i == other; }
  std::strong_ordering operator<=>(int other) const { return i <=> other; }
};
inline bool operator==(int lhs, const BothSides& rhs) {
  return lhs == rhs.i + 1;
}
inline std::strong_ordering operator<=>(int lhs, const BothSides& rhs) {
  return lhs <=> rhs.i + 1;
}

#endif  // CRUBIT_RS_BINDINGS_FROM_CC_TEST_STRUCT_OPERATORS_PRIMITIVE_LHS_COMPARISONS_H_
