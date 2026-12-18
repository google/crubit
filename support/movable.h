// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef THIRD_PARTY_CRUBIT_SUPPORT_MOVABLE_H_
#define THIRD_PARTY_CRUBIT_SUPPORT_MOVABLE_H_

#include <array>
#include <cstddef>
#include <memory>
#include <tuple>
#include <type_traits>
#include <utility>

#include "support/annotations_internal.h"
#include "support/internal/check.h"
#include "support/internal/slot.h"
#include "support/unsafe_relocate_tag.h"

namespace crubit::return_via_internal {
template <auto& Thunk>
struct MovableReturnViaTag {};
}  // namespace crubit::return_via_internal

namespace rs {

namespace internal {
// Destructively takes the value pointed to by `src`, leaving `*src`
// uninitialized. The result is a prvalue, so C++17 guaranteed copy elision
// initializes the caller's target directly, and no move constructor is required
// for relocatable types.
//
// This is a copy of `crubit::UnsafeTakeValue` from
// `crubit/support/internal/slot.h`, for compatibility with releases of that
// header that predate it.
//
// SAFETY REQUIREMENTS:
// - `*src` is initialized.
// - The caller must not use or destroy `*src` afterwards without first
//   reinitializing it.
template <typename T>
T UnsafeTakeValueCompat(T* src);

template <typename T>
inline constexpr bool kIsNonEmptyStdArray = false;

template <typename T, ::std::size_t N>
inline constexpr bool kIsNonEmptyStdArray<::std::array<T, N>> = (N > 0);

template <typename T, ::std::size_t N, ::std::size_t... I>
::std::array<T, N> UnsafeTakeArrayElementsCompat(::std::array<T, N>* src,
                                                 ::std::index_sequence<I...>) {
  return {{UnsafeTakeValueCompat(src->data() + I)...}};
}

template <typename T>
T UnsafeTakeValueCompat(T* src) {
  if constexpr (requires(T x) {
                  T(crubit::UnsafeRelocateTag{}, ::std::move(x));
                }) {
    return T(crubit::UnsafeRelocateTag{}, ::std::move(*src));
  } else if constexpr (kIsNonEmptyStdArray<T>) {
    // `std::array` can't be given an `UnsafeRelocateTag` constructor, so its
    // elements (which may themselves be arrays) are taken one by one.
    return UnsafeTakeArrayElementsCompat(
        src, ::std::make_index_sequence<::std::tuple_size_v<T>>());
  } else {
    // The husk must be destroyed *after* the return object has been
    // initialized, so the destruction is deferred to a scope guard rather than
    // written as a statement (which would force an extra move).
    struct Destroyer {
      T* src;
      ~Destroyer() { ::std::destroy_at(src); }
    } destroyer{src};
    return ::std::move(*src);
  }
}

// Relocates `*src` into the uninitialized storage at `dest`, leaving `*src`
// uninitialized. See `crubit::UnsafeTakeValue` for how each kind of type is
// relocated.
template <typename T>
void Relocate(T* dest, T* src) {
  new (dest) T(UnsafeTakeValueCompat(src));
}
}  // namespace internal

// A wrapper that makes Rust-movable (but potentially C++ non-movable) types
// C++ movable by introducing a "moved-from" state.
//
// NOTE: `rs::Movable<T>` is NOT layout-compatible with `T` due to the extra
// boolean tracking whether the value has been moved. Do not add
// `CRUBIT_INTERNAL_RUST_TYPE` here.
template <typename T>
class Movable {
 public:
  // Default constructor: constructs contained T if T is default constructible.
  Movable()
    requires(::std::is_default_constructible_v<T>)
  {
    new (&value_) T();
    valueless_after_move_ = false;
  }

  // Construct from T by moving it in.
  // Only allowed if T is C++ move constructible, to ensure temporary
  // destruction is safe.
  template <typename U = T>
    requires(!::std::is_same_v<::std::remove_cvref_t<U>, Movable> &&
             ::std::is_move_constructible_v<T> &&
             ::std::is_constructible_v<T, U &&>)
  explicit Movable(U&& x) {
    new (&value_) T(::std::forward<U>(x));
    valueless_after_move_ = false;
  }

  // Construct T in-place.
  template <typename... Args>
  explicit Movable(::std::in_place_t, Args&&... args) {
    new (&value_) T(::std::forward<Args>(args)...);
    valueless_after_move_ = false;
  }

  // Take ownership of a value stored in a Slot<T>.
  static Movable TakeFromSlot(crubit::Slot<T>&& slot) {
    return Movable(::std::move(slot));
  }

  // Moves the contained value into a Slot and leaves this object valueless.
  // Aborts if the `Movable` is already valueless.
  void MoveToSlot(crubit::Slot<T>& slot) && {
    CheckHasValue();
    internal::Relocate(slot.Get(), &value_);
    valueless_after_move_ = true;
  }

  ~Movable() {
    if (!valueless_after_move_) {
      value_.~T();
    }
  }

  Movable(Movable&& other) noexcept {
    if (!other.valueless_after_move_) {
      internal::Relocate(&value_, &other.value_);
      valueless_after_move_ = false;
      other.valueless_after_move_ = true;
    } else {
      valueless_after_move_ = true;
    }
  }

  Movable& operator=(Movable&& other) noexcept {
    if (this == &other) return *this;
    if (!valueless_after_move_) {
      value_.~T();
      valueless_after_move_ = true;
    }
    if (!other.valueless_after_move_) {
      internal::Relocate(&value_, &other.value_);
      valueless_after_move_ = false;
      other.valueless_after_move_ = true;
    }
    return *this;
  }

  // Copy constructor (only available if T is copy constructible)
  Movable(const Movable& other)
    requires(::std::is_copy_constructible_v<T>)
  {
    if (!other.valueless_after_move_) {
      new (&value_) T(other.value_);
      valueless_after_move_ = false;
    } else {
      valueless_after_move_ = true;
    }
  }

  Movable(const Movable&)
    requires(!::std::is_copy_constructible_v<T>)
  = delete;

  // Copy assignment (only available if T is copy constructible and
  // copy assignable)
  Movable& operator=(const Movable& other)
    requires(::std::is_copy_constructible_v<T> &&
             ::std::is_copy_assignable_v<T>)
  {
    if (this == &other) return *this;
    if (!valueless_after_move_ && !other.valueless_after_move_) {
      value_ = other.value_;
    } else if (!valueless_after_move_ && other.valueless_after_move_) {
      value_.~T();
      valueless_after_move_ = true;
    } else if (valueless_after_move_ && !other.valueless_after_move_) {
      new (&value_) T(other.value_);
      valueless_after_move_ = false;
    }
    return *this;
  }

  Movable& operator=(const Movable&)
    requires(!::std::is_copy_constructible_v<T> ||
             !::std::is_copy_assignable_v<T>)
  = delete;

  // Dereferences the contained value.
  //
  // The `Movable` must hold a value; dereferencing a valueless (moved-from)
  // `Movable` is undefined behavior. This is checked with `CRUBIT_DCHECK` when
  // `NDEBUG` is not defined.
  T& operator*() & {
    DCheckHasValue();
    return value_;
  }
  const T& operator*() const& {
    DCheckHasValue();
    return value_;
  }
  T&& operator*() && {
    DCheckHasValue();
    return ::std::move(value_);
  }
  const T&& operator*() const&& {
    DCheckHasValue();
    return ::std::move(value_);
  }

  T* operator->() {
    DCheckHasValue();
    return &value_;
  }
  const T* operator->() const {
    DCheckHasValue();
    return &value_;
  }

  // Implicitly unwraps an rvalue `Movable<T>` into a `T`, leaving the `Movable`
  // valueless.
  //
  // The result is a prvalue, so C++17 guaranteed copy elision initializes the
  // caller's target directly, and no C++ move constructor is required. This
  // lets code that receives a non-C++-movable `T` from a function returning
  // `rs::Movable<T>` keep using plain `T`:
  //
  //     Unmovable val = make_unmovable();
  //     Unmovable Make() { return make_unmovable(); }
  //     TakesUnmovableByConstRef(make_unmovable());
  //
  // Only rvalues convert: unwrapping an lvalue would silently leave it
  // valueless, so that requires an explicit `std::move`.
  //
  // Aborts if the `Movable` is already valueless.
  // NOLINTNEXTLINE(google-explicit-constructor)
  operator T() && {
    CheckHasValue();
    valueless_after_move_ = true;
    return internal::UnsafeTakeValueCompat(&value_);
  }

  bool valueless_after_move() const { return valueless_after_move_; }
  explicit operator bool() const { return !valueless_after_move_; }

 private:
  friend struct ::crubit::return_via_internal::ReturnViaImpl<Movable>;

  explicit Movable(crubit::Slot<T>&& slot) {
    internal::Relocate(&value_, slot.Get());
    valueless_after_move_ = false;
  }

  template <auto& Thunk, typename... Args>
  CRUBIT_INTERNAL_ALWAYS_INLINE
      CRUBIT_INTERNAL_NO_SANITIZE_NULL explicit Movable(
          ::crubit::return_via_internal::MovableReturnViaTag<Thunk>,
          Args&&... args) {
    Thunk(::std::forward<Args>(args)..., &value_);
    // Write `valueless_after_move_` after `Thunk` (and leave it without a
    // default member initializer) so LLVM knows `Thunk(..., &value_)` did not
    // clobber it when optimizing downstream checks.
    valueless_after_move_ = false;
  }

  void CheckHasValue() const {
    CRUBIT_CHECK(!valueless_after_move_)
        << "rs::Movable: cannot access a valueless (moved-from) value";
  }

  void DCheckHasValue() const {
    CRUBIT_DCHECK(!valueless_after_move_)
        << "rs::Movable: cannot access a valueless (moved-from) value";
  }

  union {
    T value_;
  };
  bool valueless_after_move_;
};

}  // namespace rs

namespace crubit::return_via_internal {

// Single partial specialization covering the primary `rs::Movable<T>` template
// and all `rs::Movable<...>` specializations (such as `Box<T>` and
// `PinBox<T>`) that befriend `ReturnViaImpl<Movable>` and expose the private
// `MovableReturnViaTag` constructor.
template <typename T>
struct ReturnViaImpl<::rs::Movable<T>> {
  template <auto& Thunk, typename... Args>
  CRUBIT_INTERNAL_ALWAYS_INLINE
      CRUBIT_INTERNAL_NO_SANITIZE_NULL static ::rs::Movable<T>
      Call(Args&&... args) {
    return ::rs::Movable<T>(MovableReturnViaTag<Thunk>{},
                            ::std::forward<Args>(args)...);
  }
};

}  // namespace crubit::return_via_internal

#endif  // THIRD_PARTY_CRUBIT_SUPPORT_MOVABLE_H_
