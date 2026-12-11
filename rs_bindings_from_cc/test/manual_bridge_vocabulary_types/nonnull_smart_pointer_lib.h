// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_MANUAL_BRIDGE_VOCABULARY_TYPES_NONNULL_SMART_POINTER_LIB_H_
#define THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_MANUAL_BRIDGE_VOCABULARY_TYPES_NONNULL_SMART_POINTER_LIB_H_

#include <memory>
#include <vector>

#include "absl/base/nullability.h"
#include "absl/functional/any_invocable.h"
#include "rs_bindings_from_cc/test/manual_bridge_vocabulary_types/common.h"

inline absl_nonnull std::unique_ptr<int> MakeNonnullUniquePtr(int value) {
  return std::make_unique<int>(value);
}

inline int UseNonnullUniquePtrByValue(absl_nonnull std::unique_ptr<int> p) {
  return *p;
}

inline absl_nonnull std::shared_ptr<int> MakeNonnullSharedPtr(int value) {
  return std::make_shared<int>(value);
}

inline int UseNonnullSharedPtrByValue(absl_nonnull std::shared_ptr<int> p) {
  return *p;
}

// A `unique_ptr` whose element type overloads `operator delete` becomes
// `virtual_unique_ptr` rather than `unique_ptr`, which is a separate branch in
// the code that spells the type.
inline absl_nonnull std::unique_ptr<OverloadedDelete>
MakeNonnullVirtualUniquePtr() {
  return std::make_unique<OverloadedDelete>();
}

// Unannotated, so it may be null: this becomes `Nullable<unique_ptr>` on the
// Rust side.
inline std::unique_ptr<int> MakeUniquePtr(int value) {
  return std::make_unique<int>(value);
}

inline int UseUniquePtrByValue(std::unique_ptr<int> p) {
  return p == nullptr ? -1 : *p;
}

inline std::shared_ptr<int> MakeSharedPtr(int value) {
  return std::make_shared<int>(value);
}

// Nullability on a template argument applies to that argument.
inline std::vector<absl_nonnull std::unique_ptr<int>> MakeVectorOfNonnull(
    int value) {
  std::vector<absl_nonnull std::unique_ptr<int>> v;
  v.push_back(std::make_unique<int>(value));
  return v;
}

inline std::vector<absl_nullable std::unique_ptr<int>> MakeVectorOfNullable(
    int value) {
  std::vector<absl_nullable std::unique_ptr<int>> v;
  v.push_back(std::make_unique<int>(value));
  v.push_back(nullptr);
  return v;
}

// Nullability on callable parameter and return types is preserved per use,
// even when both non-null and nullable variants share the same canonical
// `absl::AnyInvocable` specialization.
inline int CallWithNonnullUniquePtr(
    absl::AnyInvocable<int(absl_nonnull std::unique_ptr<int>) const> f,
    int value) {
  return f(std::make_unique<int>(value));
}

inline int CallWithNullableUniquePtr(
    absl::AnyInvocable<int(absl_nullable std::unique_ptr<int>) const> f,
    bool pass_null, int value) {
  return f(pass_null ? nullptr : std::make_unique<int>(value));
}

using NonnullCallbackAlias =
    absl::AnyInvocable<int(absl_nonnull std::unique_ptr<int>) const>;

inline int CallViaNonnullCallbackAlias(NonnullCallbackAlias f, int value) {
  return f(std::make_unique<int>(value));
}

inline int CallReturningNonnullUniquePtr(
    absl::AnyInvocable<absl_nonnull std::unique_ptr<int>(int) const> f,
    int value) {
  return *f(value);
}

inline absl::AnyInvocable<
    absl_nonnull std::unique_ptr<int>(absl_nonnull std::unique_ptr<int>) const>
MakeNonnullTransformCallable() {
  return [](absl_nonnull std::unique_ptr<int> p) ->
         absl_nonnull std::unique_ptr<int> {
           return std::make_unique<int>(*p + 1);
         };
}

#endif  // THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_MANUAL_BRIDGE_VOCABULARY_TYPES_NONNULL_SMART_POINTER_LIB_H_
