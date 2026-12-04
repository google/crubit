// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_ASSUME_LIFETIMES_CALLABLE_RETURN_H_
#define THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_ASSUME_LIFETIMES_CALLABLE_RETURN_H_

#include "absl/functional/any_invocable.h"
#include "support/lifetime_annotations.h"

// A view that borrows an `int`.
class $lifetime_params("a") IntView final {
 public:
  explicit IntView(const int& $a value) : value_(&value) {}
  int Get() const { return *value_; }

 private:
  const int* $a value_;
};

// Returns a callable whose results borrow from state owned by the callable.
//
// Lifetimes cannot be written inside a callable signature, so the lifetime of
// the `IntView` returned by the callable is unknown, and the function must be
// `unsafe`.
absl::AnyInvocable<IntView() const> MakeIntViewGetter();

// As above, with the view nested in another callable.
absl::AnyInvocable<absl::AnyInvocable<IntView() const>() const>
MakeNestedIntViewGetter();

// The view is an input of the returned callable: the Rust caller supplies a
// `IntView<'static>`, so this stays safe.
absl::AnyInvocable<int(IntView) const> MakeIntViewReader();

// A callable that returns no view stays safe.
absl::AnyInvocable<int() const> MakeIntGetter();

// The returned callable takes a reference and returns a view of it. The
// reference parameter is bound as a raw pointer, so nothing ties the view to
// it, and the function must be `unsafe`.
absl::AnyInvocable<IntView(const int&) const> MakeViewOf();

// A method that returns a callable whose results borrow from the object.
class IntViewSource final {
 public:
  explicit IntViewSource(int value) : value_(value) {}

  // The function must be `unsafe`, as for `MakeIntViewGetter`.
  absl::AnyInvocable<IntView() const> Getter() const;

 private:
  int value_;
};

#endif  // THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_ASSUME_LIFETIMES_CALLABLE_RETURN_H_
