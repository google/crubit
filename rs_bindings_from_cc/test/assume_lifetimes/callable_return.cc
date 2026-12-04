// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#include "rs_bindings_from_cc/test/assume_lifetimes/callable_return.h"

#include <memory>
#include <utility>

#include "absl/functional/any_invocable.h"

absl::AnyInvocable<IntView() const> MakeIntViewGetter() {
  auto value = std::make_unique<int>(42);
  // The returned views borrow `*value`, which the callable owns.
  return [value = std::move(value)] { return IntView(*value); };
}

absl::AnyInvocable<absl::AnyInvocable<IntView() const>() const>
MakeNestedIntViewGetter() {
  return [] { return MakeIntViewGetter(); };
}

absl::AnyInvocable<int(IntView) const> MakeIntViewReader() {
  return [](IntView view) { return view.Get(); };
}

absl::AnyInvocable<int() const> MakeIntGetter() {
  return [] { return 42; };
}

absl::AnyInvocable<IntView(const int&) const> MakeViewOf() {
  return [](const int& value) { return IntView(value); };
}

absl::AnyInvocable<IntView() const> IntViewSource::Getter() const {
  // The returned views borrow `value_`, which `*this` owns.
  return [this] { return IntView(value_); };
}
