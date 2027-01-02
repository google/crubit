// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#include "rs_bindings_from_cc/test/assume_lifetimes/callable_param.h"

#include <array>
#include <optional>
#include <string>
#include <string_view>

#include "absl/functional/any_invocable.h"
#include "absl/functional/function_ref.h"
#include "absl/strings/string_view.h"
#include "absl/types/span.h"

struct IncompleteTarget {
  int value = 99;
};

int MutateUnpinWithFunctionRef(int initial,
                               absl::FunctionRef<void(UnpinBox&)> f) {
  UnpinBox box{initial};
  f(box);
  return box.value;
}

int ReadUnpinWithFunctionRef(int value,
                             absl::FunctionRef<int(const UnpinBox&)> f) {
  UnpinBox box{value};
  return f(box);
}

int BuildNonUnpinWithFunctionRef(int initial,
                                 absl::FunctionRef<void(NonUnpinBuilder&)> f) {
  NonUnpinBuilder builder(initial);
  f(builder);
  return builder.value();
}

int ReadNonUnpinWithFunctionRef(
    int value, absl::FunctionRef<int(const NonUnpinBuilder&)> f) {
  NonUnpinBuilder builder(value);
  return f(builder);
}

int MutateUnpinWithAnyInvocable(int initial,
                                absl::AnyInvocable<void(UnpinBox&) const> f) {
  UnpinBox box{initial};
  f(box);
  return box.value;
}

int ReadUnpinWithAnyInvocable(
    int value, absl::AnyInvocable<int(const UnpinBox&) const> f) {
  UnpinBox box{value};
  return f(box);
}

int BuildNonUnpinWithAnyInvocable(
    int initial, absl::AnyInvocable<void(NonUnpinBuilder&) const> f) {
  NonUnpinBuilder builder(initial);
  f(builder);
  return builder.value();
}

int WithAbslStringViewFunctionRef(absl::FunctionRef<int(absl::string_view)> f) {
  std::string local = "hello";
  return f(local);
}

int WithAbslStringViewAnyInvocable(
    absl::AnyInvocable<int(absl::string_view) const> f) {
  std::string local = "world!";
  return f(local);
}

int WithStdStringViewAnyInvocable(
    absl::AnyInvocable<int(std::string_view) const> f) {
  std::string local = "abc";
  return f(local);
}

int WithSpanFunctionRef(absl::FunctionRef<int(absl::Span<const int>)> f) {
  std::array<int, 3> local = {10, 20, 30};
  return f(local);
}

int WithViewFunctionRef(int value, absl::FunctionRef<int(ParamIntView)> f) {
  ParamIntView view(value);
  return f(view);
}

int WithViewAnyInvocable(int value,
                         absl::AnyInvocable<int(ParamIntView) const> f) {
  ParamIntView view(value);
  return f(view);
}

int WithConstViewRefFunctionRef(int value,
                                absl::FunctionRef<int(const ParamIntView&)> f) {
  ParamIntView view(value);
  return f(view);
}

int WithOptionalViewAnyInvocable(
    int value, absl::AnyInvocable<int(std::optional<ParamIntView>) const> f) {
  ParamIntView view(value);
  return f(std::optional<ParamIntView>(view));
}

void WithIncompleteRefFunctionRef(
    absl::FunctionRef<void(const IncompleteTarget&)> f) {
  IncompleteTarget target;
  f(target);
}

int WithThreadSafeMutRefFunctionRef(
    int initial, absl::FunctionRef<int(ThreadSafeStore&)> f) {
  ThreadSafeStore store(initial);
  return f(store);
}

int WithThreadSafeConstRefFunctionRef(
    int initial, absl::FunctionRef<int(const ThreadSafeStore&)> f) {
  ThreadSafeStore store(initial);
  return f(store);
}

absl::AnyInvocable<int(const UnpinBox&) const> MakeUnpinReader() {
  return [](const UnpinBox& box) { return box.value + 1; };
}

absl::AnyInvocable<int(absl::string_view) const> MakeStringViewLengthReader() {
  return [](absl::string_view sv) { return static_cast<int>(sv.size()); };
}

absl::AnyInvocable<int(ParamIntView) const> MakeParamIntViewReader() {
  return [](ParamIntView view) { return view.Get() * 2; };
}

CallbackConfigured::CallbackConfigured(absl::FunctionRef<void(UnpinBox&)> f)
    : value(0) {
  UnpinBox box{10};
  f(box);
  value = box.value;
}
