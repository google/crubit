// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_CONVERSION_OPERATORS_CONVERSION_OPERATORS_H_
#define THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_CONVERSION_OPERATORS_CONVERSION_OPERATORS_H_

#include "rs_bindings_from_cc/test/conversion_operators/foreign_type.h"

struct ConvertsIntoIntsRef {
  int value;

  int inner_val;
  explicit operator const int&() const { return inner_val; }
  explicit operator int&() { return inner_val; }
};

struct ConvertsIntoIntImplicitly {
  int value;
  // NOLINTNEXTLINE(google-explicit-constructor)
  operator int() const;
};

struct DstLocalMovable {
  int val;
  explicit DstLocalMovable(int v) : val(v) {}
};

struct DstLocalNonMovable {
  int val;
  explicit DstLocalNonMovable(int v) : val(v) {}

  DstLocalNonMovable(const DstLocalNonMovable&) = delete;
  DstLocalNonMovable(DstLocalNonMovable&&) = delete;
};

struct ConvertsIntoVariousTypes {
  int value;

  explicit operator DstLocalMovable() const;
  explicit operator DstLocalNonMovable() const;

  explicit operator double();

  // Value conversion to foreign/primitive, which should implement Into.
  explicit operator int() const;

  explicit operator ForeignMovable() const;
  explicit operator ForeignImmovable() const;
};

struct ConvertsRvalueOnly {
  int value;
  explicit operator DstLocalMovable() &&;
};

namespace namespace_b {
struct Dst {
  int val;
};
}  // namespace namespace_b

namespace namespace_a {
struct Src {
  int value;
  explicit operator namespace_b::Dst() const;
};
}  // namespace namespace_a

struct ConvertsIntoConflictingPrimitives {
  int value;
  explicit operator char16_t() const;
  // NOLINTBEGIN(runtime/int)
  // NOLINTBEGIN(google-runtime-int)
  explicit operator unsigned short() const;
  // NOLINTEND(google-runtime-int)
  // NOLINTEND(runtime/int)
  explicit operator char32_t() const;
  explicit operator unsigned int() const;
  explicit operator int() const;
};

struct SrcWithConflictingCtor;

struct DstWithConvertingCtor {
  int val;
  explicit DstWithConvertingCtor(const SrcWithConflictingCtor& src);
};

struct SrcWithConflictingCtor {
  int value;
  explicit operator DstWithConvertingCtor() const;
  explicit operator int() const;
};

class DstView {
 public:
  explicit DstView(const int& inner [[clang::lifetimebound]]) : inner_(inner) {}

  int value() const { return inner_; }

 private:
  const int& inner_;
};

class SrcView {
 public:
  explicit SrcView(const int& inner [[clang::lifetimebound]]) : inner_(inner) {}

  explicit operator DstLocalMovable() const;
  explicit operator DstLocalNonMovable() const;
  explicit operator DstView() const [[clang::lifetimebound]];
  explicit operator const int&() const [[clang::lifetimebound]];

 private:
  const int& inner_;
};

class SrcRvalueView {
 public:
  explicit SrcRvalueView(const int& inner [[clang::lifetimebound]])
      : inner_(inner) {}

  explicit operator DstLocalMovable() &&;

 private:
  const int& inner_;
};

#endif  // THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_CONVERSION_OPERATORS_CONVERSION_OPERATORS_H_
