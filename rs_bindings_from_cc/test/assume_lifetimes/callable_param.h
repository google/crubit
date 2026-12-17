// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_ASSUME_LIFETIMES_CALLABLE_PARAM_H_
#define THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_ASSUME_LIFETIMES_CALLABLE_PARAM_H_

#include <optional>
#include <string_view>

#include "absl/functional/any_invocable.h"
#include "absl/functional/function_ref.h"
#include "absl/strings/string_view.h"
#include "absl/types/span.h"
#include "support/lifetime_annotations.h"

struct UnpinBox final {
  int value;
};

class NonUnpinBuilder final {
 public:
  explicit NonUnpinBuilder(int value) : value_(value) {}
  NonUnpinBuilder(const NonUnpinBuilder&) = delete;
  NonUnpinBuilder& operator=(const NonUnpinBuilder&) = delete;

  void SetValue(int value) { value_ = value; }
  int value() const { return value_; }

 private:
  int value_;
};

class $lifetime_params("a") ParamIntView final {
 public:
  explicit ParamIntView(const int& $a value) : value_(&value) {}
  int Get() const { return *value_; }

 private:
  const int* $a value_;
};

struct IncompleteTarget;

class [[clang::annotate("crubit_thread_safe")]] ThreadSafeStore final {
 public:
  explicit ThreadSafeStore(int value) : value_(value) {}
  int GetValue() const { return value_; }
  int AddAndGet(int delta) {
    value_ += delta;
    return value_;
  }

 private:
  int value_;
};

// References in absl::FunctionRef (Unpin, !Unpin, const, non-const).
int MutateUnpinWithFunctionRef(int initial,
                               absl::FunctionRef<void(UnpinBox&)> f);
int ReadUnpinWithFunctionRef(int value,
                             absl::FunctionRef<int(const UnpinBox&)> f);
int BuildNonUnpinWithFunctionRef(int initial,
                                 absl::FunctionRef<void(NonUnpinBuilder&)> f);
int ReadNonUnpinWithFunctionRef(
    int value, absl::FunctionRef<int(const NonUnpinBuilder&)> f);

// References in absl::AnyInvocable.
int MutateUnpinWithAnyInvocable(int initial,
                                absl::AnyInvocable<void(UnpinBox&) const> f);
int ReadUnpinWithAnyInvocable(int value,
                              absl::AnyInvocable<int(const UnpinBox&) const> f);
int BuildNonUnpinWithAnyInvocable(
    int initial, absl::AnyInvocable<void(NonUnpinBuilder&) const> f);

// absl::string_view and std::string_view in callables.
int WithAbslStringViewFunctionRef(absl::FunctionRef<int(absl::string_view)> f);
int WithAbslStringViewAnyInvocable(
    absl::AnyInvocable<int(absl::string_view) const> f);
int WithStdStringViewAnyInvocable(
    absl::AnyInvocable<int(std::string_view) const> f);

// absl::Span in callables.
int WithSpanFunctionRef(absl::FunctionRef<int(absl::Span<const int>)> f);

// Lifetime-parameterized record in callables (by value, by ref, in optional).
int WithViewFunctionRef(int value, absl::FunctionRef<int(ParamIntView)> f);
int WithViewAnyInvocable(int value,
                         absl::AnyInvocable<int(ParamIntView) const> f);
int WithConstViewRefFunctionRef(int value,
                                absl::FunctionRef<int(const ParamIntView&)> f);
int WithOptionalViewAnyInvocable(
    int value, absl::AnyInvocable<int(std::optional<ParamIntView>) const> f);

// Incomplete type reference in callables (binds as CRef / CMut).
void WithIncompleteRefFunctionRef(
    absl::FunctionRef<void(const IncompleteTarget&)> f);

// CRUBIT_THREAD_SAFE references in callables (bind as `&ThreadSafeStore`).
int WithThreadSafeMutRefFunctionRef(int initial,
                                    absl::FunctionRef<int(ThreadSafeStore&)> f);
int WithThreadSafeConstRefFunctionRef(
    int initial, absl::FunctionRef<int(const ThreadSafeStore&)> f);

// Returned callables with reference / view / string_view parameters.
absl::AnyInvocable<int(const UnpinBox&) const> MakeUnpinReader();
absl::AnyInvocable<int(absl::string_view) const> MakeStringViewLengthReader();
absl::AnyInvocable<int(ParamIntView) const> MakeParamIntViewReader();

// Constructor taking absl::FunctionRef with a reference parameter (tests
// From/CtorNew with HRTB lifetimes).
struct CallbackConfigured final {
  explicit CallbackConfigured(absl::FunctionRef<void(UnpinBox&)> f);
  int value;
};

#endif  // THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_ASSUME_LIFETIMES_CALLABLE_PARAM_H_
