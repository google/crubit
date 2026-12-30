// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#include "rs_bindings_from_cc/test/consume_absl/uses_optional_ref.h"

#include <cstddef>
#include <string>

#include "absl/time/clock_interface.h"
#include "absl/time/time.h"
#include "absl/types/optional_ref.h"

int ReadOptionalConstInt(absl::optional_ref<const int> x) {
  return x.has_value() ? *x : -1;
}

bool IncrementOptionalInt(absl::optional_ref<int> x) {
  if (!x.has_value()) return false;
  ++(*x);
  return true;
}

int ReadOptionalConstIntAlias(OptionalConstIntAlias x) {
  return x.has_value() ? *x : -1;
}

int TrivialValue::AddOptional(
    absl::optional_ref<const TrivialValue> other) const {
  return other.has_value() ? value + other->value : value;
}

bool TrivialValue::AddIntoOptional(
    absl::optional_ref<TrivialValue> other) const {
  if (!other.has_value()) return false;
  other->value += value;
  return true;
}

int ReadOptionalTrivial(absl::optional_ref<const TrivialValue> v) {
  return v.has_value() ? v->value : -1;
}

bool AddToOptionalTrivial(absl::optional_ref<TrivialValue> v, int delta) {
  if (!v.has_value()) return false;
  v->value += delta;
  return true;
}

int ReadOptionalNonUnpin(absl::optional_ref<const NonUnpinValue> v) {
  return v.has_value() ? v->value : -1;
}

bool AddToOptionalNonUnpin(absl::optional_ref<NonUnpinValue> v, int delta) {
  if (!v.has_value()) return false;
  v->value += delta;
  return true;
}

int IncrementOptionalThreadSafe(absl::optional_ref<ThreadSafeCounter> counter,
                                int delta) {
  if (!counter.has_value()) return -1;
  return counter->FetchAdd(delta);
}

int ReadOptionalConstThreadSafe(
    absl::optional_ref<const ThreadSafeCounter> counter) {
  return counter.has_value() ? counter->Load() : -1;
}

absl::Time TimeNowOrZero(absl::optional_ref<absl::Clock> clock) {
  if (!clock.has_value()) return absl::UnixEpoch();
  return clock->TimeNow();
}

size_t OptionalStringSize(absl::optional_ref<const std::string> s) {
  return s.has_value() ? s->size() : 0;
}

const NonUnpinValue& PickOrFallback(
    absl::optional_ref<const NonUnpinValue> primary,
    const NonUnpinValue& fallback) {
  return primary.has_value() ? *primary : fallback;
}

const NonUnpinValue& ValueOrStaticDefault(
    absl::optional_ref<const NonUnpinValue> primary) {
  static const NonUnpinValue kDefault(-42);
  return primary.has_value() ? *primary : kDefault;
}

struct ForwardDeclared {
  int value;
};

ForwardDeclaredOwner::ForwardDeclaredOwner(int value)
    : ptr_(new ForwardDeclared{value}) {}

ForwardDeclaredOwner::~ForwardDeclaredOwner() { delete ptr_; }

const ForwardDeclared& ForwardDeclaredOwner::GetConst() const { return *ptr_; }

ForwardDeclared& ForwardDeclaredOwner::GetMut() { return *ptr_; }

int ReadForwardDeclared(absl::optional_ref<const ForwardDeclared> p) {
  return p.has_value() ? p->value : -1;
}

bool AddToForwardDeclared(absl::optional_ref<ForwardDeclared> p, int delta) {
  if (!p.has_value()) return false;
  p->value += delta;
  return true;
}
