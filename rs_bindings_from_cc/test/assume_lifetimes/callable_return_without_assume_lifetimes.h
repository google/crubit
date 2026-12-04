// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_ASSUME_LIFETIMES_CALLABLE_RETURN_WITHOUT_ASSUME_LIFETIMES_H_
#define THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_ASSUME_LIFETIMES_CALLABLE_RETURN_WITHOUT_ASSUME_LIFETIMES_H_

#include <string_view>

#include "absl/functional/any_invocable.h"
#include "rs_bindings_from_cc/test/assume_lifetimes/callable_return.h"

// This target does not use `assume_lifetimes`, but `IntView` comes from one
// that does, so the returned callable's results are still bound as
// `IntView<'static>`, and the function must be `unsafe`.
absl::AnyInvocable<IntView() const> MakeIntViewGetterWithoutAssumeLifetimes();

// `std::string_view` is not bound as `'static` here, so this stays safe.
absl::AnyInvocable<std::string_view() const>
MakeStringViewGetterWithoutAssumeLifetimes();

#endif  // THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_ASSUME_LIFETIMES_CALLABLE_RETURN_WITHOUT_ASSUME_LIFETIMES_H_
