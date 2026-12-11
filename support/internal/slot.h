// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// In-place construction of Rust-movable types which might not be C++-movable.

#ifndef CRUBIT_SUPPORT_INTERNAL_RETURN_VALUE_SLOT_H_
#define CRUBIT_SUPPORT_INTERNAL_RETURN_VALUE_SLOT_H_

#include <array>
#include <cstddef>
#include <memory>
#include <type_traits>
#include <utility>

#include "support/annotations_internal.h"
#include "support/unsafe_relocate_tag.h"

namespace crubit {

// Destructively takes the value pointed to by `src`, leaving `*src`
// uninitialized.
//
// This is the counterpart of `rs::internal::Relocate` for callers which need a
// value rather than a destination to construct into: because the result is a
// prvalue, C++17 guaranteed copy elision initializes the caller's target
// directly, so no move constructor is required for relocatable types.
//
// Both branches leave `*src` uninitialized, so the caller's obligation does not
// depend on which one is taken:
//   * a type with an `(UnsafeRelocateTag, T&&)` constructor is relocated, and
//     never had a moved-from state to destroy;
//   * any other type is C++-moved, and the moved-from husk is destroyed here.
//
// SAFETY REQUIREMENTS:
// - `*src` is initialized.
// - The caller must not use or destroy `*src` afterwards without first
//   reinitializing it.
//
// The relocating constructor call is exempt from UBSan's null check on `this`:
// `this` is the caller's return object, and the check would otherwise stop the
// optimizer from having a callee write its result straight into it.
template <typename T>
CRUBIT_INTERNAL_NO_SANITIZE_NULL T UnsafeTakeValue(T* src) {
  if constexpr (requires(T x) { T(UnsafeRelocateTag{}, std::move(x)); }) {
    return T(UnsafeRelocateTag{}, std::move(*src));
  } else {
    // The husk must be destroyed *after* the return object has been
    // initialized, so the destruction is deferred to a scope guard rather than
    // written as a statement (which would force an extra move).
    struct Destroyer {
      T* src;
      ~Destroyer() { std::destroy_at(src); }
    } destroyer{src};
    return std::move(*src);
  }
}

// A deferred `UnsafeTakeValue(src)`, for passing a value through a forwarding
// function such as `std::construct_at`.
//
// Forwarding the prvalue returned by `UnsafeTakeValue` would bind it to a
// reference, so the eventual parameter would be initialized from an xvalue,
// which requires a move constructor. When this wrapper is forwarded instead,
// the parameter is initialized from the result of the conversion function,
// which is a prvalue, so no move constructor is required.
//
// SAFETY REQUIREMENTS: as for `UnsafeTakeValue`. Additionally, the conversion
// must happen exactly once.
template <typename T>
class UnsafeTakeValueOnConversion {
 public:
  explicit UnsafeTakeValueOnConversion(T* src) : src_(src) {}

  // NOLINTNEXTLINE(google-explicit-constructor)
  operator T() && { return UnsafeTakeValue(src_); }

 private:
  T* src_;
};

template <typename T>
UnsafeTakeValueOnConversion(T*) -> UnsafeTakeValueOnConversion<T>;

// `Slot<T>` provides a slot that can store a relocatable return value.
// This class is used to return non-`#[repr(C)]` structs from Rust
// into C++ in a way that is compatible with the ABI of `extern "C"` Rust
// thunks.
//
// An example will help to illustrate the purpose of this class:
//
//     ```rs
//     pub struct SomeStruct(...);
//     pub fn foo(arg1: i32, arg2: i32) -> SomeStruct { unimplemented!() }
//     ```
//
// The generated C++ header will look like this:
//
//     ```cc
//              inline SomeStruct foo(int32_t arg1, int32_t arg2) {
//     /* 1 */    crubit::Slot<SomeStruct> __ret;
//     /* 2 */    __rust_thunk_for_foo(arg1, arg2, __ret.GetSlotPtr());
//     /* 3 */    return __ret.AssumeInitAndTakeValue();
//              }
//     }
// ```
//
// `Slot` helps to coordinate when C++ constructors and destructors
// run in the example above:
// - `SomeStruct`'s constructor should *not* run on line 1.
// - Rust thunk can populates the return slot on line 2.
//   The Rust thunk may panic without populating the return slot - in this
//   case nothing should operate on the uninitialized `SomeStruct` value
//   (this is accomplished by Slot having an empty/no-op destructor)
// - `SomeStruct`'s move constructor will run on line 3 (moving the return value
//   out of `Slot::value_`, and then destructing the moved-away
//   `Slot::value_`).
//
// Behavior of `Slot<T>` in steps 1 and 2 is identical to
// `MaybeUninit<T>` in Rust, but the behavior on line 3 is a bit different:
// there is an extra call to a move constructor in C++, but there are no move
// constructors in Rust.
template <typename T>
class Slot {
 public:
  // Creates `Slot` in an uninitialized state.
  Slot() {
    // Leaving `value_` uninitialized / not invoking any constructor of `T`.
  }

  // Creates `Slot` with the given value.
  explicit constexpr Slot(T&& x) : value_(std::move(x)) {}

  // Gets a pointer to the slot where the return value may be written.
  //
  // SAFETY REQUIREMENTS:
  // - Caller should not read from the returned pointer before the value has
  //   been initialized.
  // - Caller should only write to the returned pointer while the
  //   `Slot` is in an uninitialized state (i.e. care should be taken
  //   to avoid writing to the slot twice, potentially overwriting a value
  //   without calling its destructor).
  T* Get() { return &value_; }

  // Destructively takes and returns the contained value, using relocation if
  // possible, or moves if not.
  //
  // Leaves the value contained in `Slot` uninitialized.
  //
  // SAFETY REQUIREMENTS: The contained value is initialized.
  T AssumeInitAndTakeValue() && { return UnsafeTakeValue(&value_); }

  // SAFETY REQUIREMENTS: The value contained in `other` must be initialized
  // (but may be moved-from).
  Slot(Slot&& other) {
    if constexpr (requires(T x) { T(UnsafeRelocateTag{}, std::move(x)); }) {
      new (&value_) T(UnsafeRelocateTag{}, std::move(other.value_));
    } else {
      new (&value_) T(std::move(other.value_));
      std::destroy_at(&other.value_);
    }
  }

  // Does not destroy the contained value.
  //
  // Before `~Slot()` is invoked, the contained value should be
  // destroyed by the user (typically, by calling `AssumeInitAndTakeValue`).  If
  // the contained value is left initialized by the time `~Slot()`
  // runs, the value is leaked.
  ~Slot() {
    // Not destroying or otherwise using `value_`.
  }

  Slot(const Slot&) = delete;
  Slot& operator=(const Slot&) = delete;
  Slot& operator=(Slot&&) = delete;

 private:
  // Use a union to allow us full manual control of the initialization and
  // destruction of the value.
  union {
    T value_;
  };
};

template <typename T>
Slot(T) -> Slot<T>;

template <typename T, std::size_t N, std::size_t... I>
CRUBIT_INTERNAL_NO_SANITIZE_NULL constexpr std::array<T, N> unsafe_move_array(
    T* ptr, std::index_sequence<I...>) {
  return {{T(UnsafeRelocateTag{}, std::move(ptr[I]))...}};
}

// TODO: b/451981992 - This works for single-level arrays, but we'd like to
// support arbitrary composite types that include arrays in Slot.
template <typename UT, unsigned S>
class Slot<std::array<UT, S>> {
 public:
  using T = std::array<UT, S>;
  Slot() {}
  explicit constexpr Slot(T&& x) {
    if constexpr (requires(UT t) { UT(UnsafeRelocateTag{}, std::move(t)); }) {
      memcpy(value_.data(), x.data(), sizeof(UT) * S);
    } else {
      value_ = std::move(x);
    }
  }
  T* Get() { return &value_; }
  T AssumeInitAndTakeValue() && {
    if constexpr (requires(UT x) { UT(UnsafeRelocateTag{}, std::move(x)); }) {
      return unsafe_move_array<UT, S>(value_.data(),
                                      std::make_index_sequence<S>());
    } else {
      return UnsafeTakeValue(&value_);
    }
  }
  Slot(Slot&& other) { value_ = std::move(other.value_); }
  ~Slot() {}

  Slot(const Slot&) = delete;
  Slot& operator=(const Slot&) = delete;
  Slot& operator=(Slot&&) = delete;

 private:
  union {
    T value_;
  };
};

// `UnsafeTakeValue` for arrays, which have no `(UnsafeRelocateTag, T&&)`
// constructor of their own: relocates element by element when the element type
// is relocatable.
template <typename UT, std::size_t S>
CRUBIT_INTERNAL_NO_SANITIZE_NULL std::array<UT, S> UnsafeTakeValue(
    std::array<UT, S>* src) {
  if constexpr (requires(UT x) { UT(UnsafeRelocateTag{}, std::move(x)); }) {
    return unsafe_move_array<UT, S>(src->data(), std::make_index_sequence<S>());
  } else {
    struct Destroyer {
      std::array<UT, S>* src;
      ~Destroyer() { std::destroy_at(src); }
    } destroyer{src};
    return std::move(*src);
  }
}

namespace return_via_internal {

template <typename... Params>
struct LastParam;

template <typename T>
struct LastParam<T> {
  using type = T;
};

template <typename First, typename... Rest>
struct LastParam<First, Rest...> : LastParam<Rest...> {};

// Deduce `R` from a thunk pointer `F*` by matching a function pointer parameter
// `void (*)(First, Rest...)`. Unlike partial specialization on `void(...)`,
// Clang's function-pointer conversion strips parameter-level function-type
// attributes such as `[[clang::noescape]]` (as well as `noexcept`) when
// matching `DeduceLastParam`, while `ReturnVia` itself keeps the original
// function-reference template parameter `auto& Thunk` so those attributes
// remain intact and `Thunk(...)` lowers as a direct call without CFI
// indirect-call checks.
template <typename First, typename... Rest>
::std::type_identity<typename LastParam<First, Rest...>::type> DeduceLastParam(
    void (*)(First, Rest...));

template <typename First, typename... Rest>
::std::type_identity<typename LastParam<First, Rest...>::type> DeduceLastParam(
    void (*)(First, Rest...) noexcept);

template <typename F, typename = void>
struct DeducedReturnType {};

template <typename F>
struct DeducedReturnType<
    F, ::std::void_t<decltype(DeduceLastParam(::std::declval<F*>()))>> {
  using Ptr = ::std::remove_cv_t<typename decltype(DeduceLastParam(
      ::std::declval<F*>()))::type>;
  static_assert(::std::is_pointer_v<Ptr>,
                "ReturnVia thunk's last parameter must be a pointer");
  using type = ::std::remove_pointer_t<Ptr>;
};

// Internal customization point for `crubit::ReturnVia`.
// Only Crubit support headers may specialize this template.
template <typename R>
struct ReturnViaImpl {
  // Calls `Thunk(args..., out)`, where `out` points to uninitialized storage
  // for an `R` that the thunk initializes, and returns the resulting value.
  //
  // We use a `union` member rather than `reinterpret_cast<R*>` of an
  // `unsigned char[]` buffer because `R` is typically not an implicit-lifetime
  // type and `unsigned char` is not pointer-interconvertible with `R`. Instead,
  // `&storage.value` already has type `R*` naming the member subobject, and the
  // `extern "C"` thunk initializes `*out` across the FFI boundary (as `Slot`
  // does). The local union is marked `[[clang::uninitialized]]` so
  // `-ftrivial-auto-var-init` does not fill storage the thunk always
  // overwrites, and `Call` is exempt from UBSan's null check on `this` so the
  // optimizer can let `Thunk` write straight into the caller's return object.
  template <auto& Thunk, typename... Args>
  CRUBIT_INTERNAL_ALWAYS_INLINE CRUBIT_INTERNAL_NO_SANITIZE_NULL static R Call(
      Args&&... args) {
    union Storage {
      Storage() {}
      ~Storage() {}
      R value;
    };
    CRUBIT_INTERNAL_UNINITIALIZED Storage storage;
    R* out = &storage.value;
    Thunk(::std::forward<Args>(args)..., out);
    return UnsafeTakeValue(out);
  }
};

}  // namespace return_via_internal

// Calls `Thunk(args..., out)`, where `out` points to uninitialized storage for
// the result that the thunk initializes, and returns the resulting `R` value.
//
// Passing `Thunk` as a function-reference non-type template parameter (`auto&`)
// ensures Clang lowers the call as a direct call rather than an indirect call
// through a function pointer, avoiding `-fsanitize=cfi-icall` mismatches across
// the C++/Rust FFI boundary.
//
// SAFETY REQUIREMENTS: `Thunk` must initialize `*out` before returning.
template <typename R, auto& Thunk, typename... Args>
CRUBIT_INTERNAL_ALWAYS_INLINE CRUBIT_INTERNAL_NO_SANITIZE_NULL inline R
ReturnVia(Args&&... args) {
  return return_via_internal::ReturnViaImpl<R>::template Call<Thunk>(
      ::std::forward<Args>(args)...);
}

// Overload that deduces `R` from the out-pointer parameter (last parameter) of
// `Thunk`, for `void Thunk(params..., R*)`.
template <auto& Thunk, typename... Args,
          typename R = typename return_via_internal::DeducedReturnType<
              ::std::remove_reference_t<decltype(Thunk)>>::type>
CRUBIT_INTERNAL_ALWAYS_INLINE CRUBIT_INTERNAL_NO_SANITIZE_NULL inline R
ReturnVia(Args&&... args) {
  return return_via_internal::ReturnViaImpl<R>::template Call<Thunk>(
      ::std::forward<Args>(args)...);
}

// Overload that deduces `Inner` from `Thunk`'s last `Inner*` parameter and
// returns `Wrapper<Inner>` via `ReturnViaImpl<Wrapper<Inner>>`.
template <template <typename> class Wrapper, auto& Thunk, typename... Args,
          typename Inner = typename return_via_internal::DeducedReturnType<
              ::std::remove_reference_t<decltype(Thunk)>>::type>
CRUBIT_INTERNAL_ALWAYS_INLINE
    CRUBIT_INTERNAL_NO_SANITIZE_NULL inline Wrapper<Inner>
    ReturnVia(Args&&... args) {
  return return_via_internal::ReturnViaImpl<Wrapper<Inner>>::template Call<
      Thunk>(::std::forward<Args>(args)...);
}

}  // namespace crubit

#endif  // CRUBIT_SUPPORT_INTERNAL_RETURN_VALUE_SLOT_H_
