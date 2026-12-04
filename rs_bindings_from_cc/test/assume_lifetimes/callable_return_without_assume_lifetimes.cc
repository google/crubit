// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#include "rs_bindings_from_cc/test/assume_lifetimes/callable_return_without_assume_lifetimes.h"

#include <string_view>

#include "absl/functional/any_invocable.h"
#include "rs_bindings_from_cc/test/assume_lifetimes/callable_return.h"

absl::AnyInvocable<IntView() const> MakeIntViewGetterWithoutAssumeLifetimes() {
  return MakeIntViewGetter();
}

absl::AnyInvocable<std::string_view() const>
MakeStringViewGetterWithoutAssumeLifetimes() {
  return [] { return std::string_view("abc"); };
}
