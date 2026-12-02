// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Live-at-HEAD helper for calling Rust out-pointer thunks.
//
// COMPATIBILITY CONTRACT:
// This header is always built at HEAD rather than flavor-selected from a
// Crosstool release, whereas generated bindings using a released
// `cc_bindings_from_rs` binary may continue to emit
// `::crubit::ReturnVia<T>(&thunk, args...)`. Once a released generator emits
// calls to `::crubit::ReturnVia`, its name, namespace, and call shape must
// remain source-compatible until all such generator releases have aged out.

#ifndef THIRD_PARTY_CRUBIT_SUPPORT_RETURN_VIA_H_
#define THIRD_PARTY_CRUBIT_SUPPORT_RETURN_VIA_H_

#include <array>
#include <cstddef>
#include <memory>
#include <utility>

#include "support/annotations_internal.h"
#include "support/unsafe_relocate_tag.h"

namespace crubit {
namespace return_via_internal {

template <typename T, ::std::size_t N, ::std::size_t... I>
CRUBIT_INTERNAL_NO_SANITIZE_NULL constexpr ::std::array<T, N> UnsafeMoveArray(
    T* ptr, ::std::index_sequence<I...>) {
  return {{T(UnsafeRelocateTag{}, ::std::move(ptr[I]))...}};
}

// Destructively takes the value pointed to by `src`, leaving `*src`
// uninitialized. See `crubit::ReturnVia`.
template <typename T>
CRUBIT_INTERNAL_NO_SANITIZE_NULL T TakeValue(T* src) {
  if constexpr (requires(T x) { T(UnsafeRelocateTag{}, ::std::move(x)); }) {
    return T(UnsafeRelocateTag{}, ::std::move(*src));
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

template <typename UT, ::std::size_t S>
CRUBIT_INTERNAL_NO_SANITIZE_NULL ::std::array<UT, S> TakeValue(
    ::std::array<UT, S>* src) {
  if constexpr (requires(UT x) { UT(UnsafeRelocateTag{}, ::std::move(x)); }) {
    return UnsafeMoveArray<UT, S>(src->data(), ::std::make_index_sequence<S>());
  } else {
    struct Destroyer {
      ::std::array<UT, S>* src;
      ~Destroyer() { ::std::destroy_at(src); }
    } destroyer{src};
    return ::std::move(*src);
  }
}

}  // namespace return_via_internal

// Calls `thunk(args..., out)`, where `out` points to uninitialized storage for
// a `T` that the thunk initializes, and returns the resulting value.
//
// This is how generated bindings call a Rust thunk that returns its result
// through an out-pointer.
//
// We use a `union` member rather than `reinterpret_cast<T*>` of an
// `unsigned char[]` buffer because `T` is typically not an implicit-lifetime
// type and `unsigned char` is not pointer-interconvertible with `T`. Instead,
// `&storage.value` already has type `T*` naming the member subobject, and the
// `extern "C"` thunk initializes `*out` across the FFI boundary (as `Slot`
// does). The local union is marked `[[clang::uninitialized]]` so
// `-ftrivial-auto-var-init` does not fill storage the thunk always overwrites,
// and `ReturnVia` is exempt from UBSan's null check on `this` so the optimizer
// can let `thunk` write straight into the caller's return object.
//
// SAFETY REQUIREMENTS: `thunk` must initialize `*out` before returning.
template <typename T, typename F, typename... Args>
CRUBIT_INTERNAL_ALWAYS_INLINE CRUBIT_INTERNAL_NO_SANITIZE_NULL inline T
ReturnVia(F* thunk, Args&&... args) {
  union Storage {
    Storage() {}
    ~Storage() {}
    T value;
  };
  CRUBIT_INTERNAL_UNINITIALIZED Storage storage;
  T* out = &storage.value;
  thunk(::std::forward<Args>(args)..., out);
  return return_via_internal::TakeValue(out);
}

}  // namespace crubit

#endif  // THIRD_PARTY_CRUBIT_SUPPORT_RETURN_VIA_H_
