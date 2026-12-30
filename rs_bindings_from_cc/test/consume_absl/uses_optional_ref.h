// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_CONSUME_ABSL_USES_OPTIONAL_REF_H_
#define THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_CONSUME_ABSL_USES_OPTIONAL_REF_H_

#include <atomic>
#include <cstddef>
#include <string>
#include <string_view>

#include "absl/time/clock_interface.h"
#include "absl/time/time.h"
#include "absl/types/optional_ref.h"
#include "support/annotations.h"

int ReadOptionalConstInt(absl::optional_ref<const int> x);
bool IncrementOptionalInt(absl::optional_ref<int> x);

// Top-level const qualification on the optional_ref parameter itself.
inline int ReadTopLevelConstOptionalInt(const absl::optional_ref<const int> x) {
  return x.has_value() ? *x : -1;
}

// A C++ using alias of optional_ref.
using OptionalConstIntAlias = absl::optional_ref<const int>;
int ReadOptionalConstIntAlias(OptionalConstIntAlias x);

// Trivial / Unpin struct.
struct TrivialValue {
  int value = 0;

  int AddOptional(absl::optional_ref<const TrivialValue> other) const;
  bool AddIntoOptional(absl::optional_ref<TrivialValue> other) const;
};

int ReadOptionalTrivial(absl::optional_ref<const TrivialValue> v);
bool AddToOptionalTrivial(absl::optional_ref<TrivialValue> v, int delta);

// Non-Unpin struct (custom move constructor, non-trivial ABI).
struct NonUnpinValue {
  explicit NonUnpinValue(int v) : value(v) {}
  NonUnpinValue(const NonUnpinValue&) = delete;
  NonUnpinValue(NonUnpinValue&& other) noexcept : value(other.value) {}
  int value;
};

int ReadOptionalNonUnpin(absl::optional_ref<const NonUnpinValue> v);
bool AddToOptionalNonUnpin(absl::optional_ref<NonUnpinValue> v, int delta);

// CRUBIT_THREAD_SAFE non-Unpin type: `absl::optional_ref<ThreadSafeCounter>`
// binds as `Option<&ThreadSafeCounter>` (shared reference), matching
// `ThreadSafeCounter&`.
class CRUBIT_THREAD_SAFE ThreadSafeCounter {
 public:
  explicit ThreadSafeCounter(int initial) : count_(initial) {}
  ThreadSafeCounter(const ThreadSafeCounter&) = delete;
  virtual ~ThreadSafeCounter() = default;

  int FetchAdd(int delta) {
    return count_.fetch_add(delta, std::memory_order_relaxed);
  }
  int Load() const { return count_.load(std::memory_order_relaxed); }

 private:
  std::atomic<int> count_;
};

int IncrementOptionalThreadSafe(absl::optional_ref<ThreadSafeCounter> counter,
                                int delta);
int ReadOptionalConstThreadSafe(
    absl::optional_ref<const ThreadSafeCounter> counter);

// Real `absl::Clock` (CRUBIT_THREAD_SAFE abstract base class).
absl::Time TimeNowOrZero(absl::optional_ref<absl::Clock> clock);

// Layout-compatible std::string behind optional_ref.
size_t OptionalStringSize(absl::optional_ref<const std::string> s);

// Lifetimebound propagation from optional_ref parameter to reference return.
const NonUnpinValue& PickOrFallback(
    absl::optional_ref<const NonUnpinValue> primary [[clang::lifetimebound]],
    const NonUnpinValue& fallback [[clang::lifetimebound]]);

// Single-input default lifetime elision from optional_ref parameter to return.
const NonUnpinValue& ValueOrStaticDefault(
    absl::optional_ref<const NonUnpinValue> primary);

// Constructors taking optional_ref for Unpin (`From`) and !Unpin (`CtorNew`).
struct UnpinFromOptionalInt {
  explicit UnpinFromOptionalInt(absl::optional_ref<const int> x)
      : value(x.has_value() ? *x : -1) {}
  int value;
};

struct NonUnpinFromOptionalInt {
  explicit NonUnpinFromOptionalInt(absl::optional_ref<const int> x)
      : value(x.has_value() ? *x : -1) {}
  NonUnpinFromOptionalInt(const NonUnpinFromOptionalInt&) = delete;
  int value;
};

// Forward-declared type behind optional_ref binds as `Option<CRef<...>>` /
// `Option<CMut<...>>`, matching `const ForwardDeclared&` / `ForwardDeclared&`.
struct ForwardDeclared;

class ForwardDeclaredOwner {
 public:
  explicit ForwardDeclaredOwner(int value);
  ~ForwardDeclaredOwner();
  ForwardDeclaredOwner(const ForwardDeclaredOwner&) = delete;

  const ForwardDeclared& GetConst() const;
  ForwardDeclared& GetMut();

 private:
  ForwardDeclared* ptr_;
};

int ReadForwardDeclared(absl::optional_ref<const ForwardDeclared> p);
bool AddToForwardDeclared(absl::optional_ref<ForwardDeclared> p, int delta);

// `operator()` and `operator=` taking `absl::optional_ref`.
struct OptionalRefOperators {
  int value = 0;

  int operator()(absl::optional_ref<const int> x) const {
    return x.has_value() ? value + *x : value;
  }

  OptionalRefOperators& operator=(absl::optional_ref<const int> x) {
    value = x.has_value() ? *x : -1;
    return *this;
  }
};

// Struct holding an unsupported `absl::optional_ref` field alongside a usable
// sibling field: the `optional_ref` field becomes an opaque blob while the
// sibling field remains accessible.
struct StructWithOptionalRefField {
  explicit StructWithOptionalRefField(int tag) : tag(tag) {}
  absl::optional_ref<const int> ref;
  int tag;
};

// Private `absl::optional_ref` field with `[[clang::lifetimebound]]`
// constructor gives the class lifetime arity 1.
class PrivateOptionalRefHolder {
 public:
  explicit PrivateOptionalRefHolder(absl::optional_ref<const int> x
                                    [[clang::lifetimebound]])
      : x_(x) {}

  int GetOr(int fallback) const { return x_.has_value() ? *x_ : fallback; }

 private:
  absl::optional_ref<const int> x_;
};

// Hidden friend found via ADL on `absl::optional_ref<const T>`.
struct HiddenFriendWithOptionalRef {
  int value;

  friend int ReadViaAdl(
      absl::optional_ref<const HiddenFriendWithOptionalRef> v) {
    return v.has_value() ? v->value : -1;
  }
};

// `std::string_view` behind `absl::optional_ref` in free functions,
// constructors, and assignment operators under `assume_lifetimes`.
inline size_t OptionalStringViewSize(
    absl::optional_ref<const std::string_view> sv) {
  return sv.has_value() ? sv->size() : 0;
}

struct OptionalStringViewHolder {
  explicit OptionalStringViewHolder(
      absl::optional_ref<const std::string_view> sv)
      : size(sv.has_value() ? sv->size() : 0) {}
  OptionalStringViewHolder& operator=(
      absl::optional_ref<const std::string_view> sv) {
    size = sv.has_value() ? sv->size() : 0;
    return *this;
  }
  size_t size;
};

#endif  // THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_CONSUME_ABSL_USES_OPTIONAL_REF_H_
