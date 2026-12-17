// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#include "rs_bindings_from_cc/test/conversion_operators/conversion_operators.h"

#include "rs_bindings_from_cc/test/conversion_operators/foreign_type.h"

ConvertsIntoIntImplicitly::operator int() const { return value; }

ConvertsIntoVariousTypes::operator DstLocalMovable() const {
  return DstLocalMovable(value);
}

ConvertsIntoVariousTypes::operator DstLocalNonMovable() const {
  return DstLocalNonMovable(value);
}

ConvertsIntoVariousTypes::operator int() const { return value; }

ConvertsIntoVariousTypes::operator double() { return value; }

ConvertsIntoVariousTypes::operator ForeignMovable() const {
  return ForeignMovable(value);
}

ConvertsIntoVariousTypes::operator ForeignImmovable() const {
  return ForeignImmovable(value);
}

ConvertsRvalueOnly::operator DstLocalMovable() && {
  return DstLocalMovable(value);
}

namespace namespace_a {
Src::operator namespace_b::Dst() const { return namespace_b::Dst{value}; }
}  // namespace namespace_a

ConvertsIntoConflictingPrimitives::operator char16_t() const {
  return static_cast<char16_t>(value);
}

// NOLINTBEGIN(runtime/int)
// NOLINTBEGIN(google-runtime-int)
ConvertsIntoConflictingPrimitives::operator unsigned short() const {
  return static_cast<unsigned short>(value);
}
// NOLINTEND(google-runtime-int)
// NOLINTEND(runtime/int)

ConvertsIntoConflictingPrimitives::operator char32_t() const {
  return static_cast<char32_t>(value);
}

ConvertsIntoConflictingPrimitives::operator unsigned int() const {
  return static_cast<unsigned int>(value);
}

ConvertsIntoConflictingPrimitives::operator int() const { return value; }

DstWithConvertingCtor::DstWithConvertingCtor(const SrcWithConflictingCtor& src)
    : val(src.value) {}

SrcWithConflictingCtor::operator DstWithConvertingCtor() const {
  return DstWithConvertingCtor(*this);
}

SrcWithConflictingCtor::operator int() const { return value; }

SrcView::operator DstLocalMovable() const { return DstLocalMovable(inner_); }

SrcView::operator DstLocalNonMovable() const {
  return DstLocalNonMovable(inner_);
}

SrcView::operator DstView() const [[clang::lifetimebound]] {
  return DstView(inner_);
}

SrcView::operator const int&() const [[clang::lifetimebound]] { return inner_; }

SrcRvalueView::operator DstLocalMovable() && { return DstLocalMovable(inner_); }
