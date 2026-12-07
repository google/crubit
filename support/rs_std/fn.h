// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// IWYU pragma: private, include "support/rs/fn.h"

#ifndef THIRD_PARTY_CRUBIT_SUPPORT_RS_STD_FN_H_
#define THIRD_PARTY_CRUBIT_SUPPORT_RS_STD_FN_H_

#include <cstddef>
#include <functional>
#include <type_traits>
#include <utility>

#include "support/internal/slot.h"

// Disables the control-flow integrity check of indirect calls in a function.
#if defined(__clang__) && !defined(__apple_build_version__) && \
    __clang_major__ >= 16
#define CRUBIT_INTERNAL_NO_SANITIZE_CFI [[gnu::no_sanitize("cfi", "kcfi")]]
#elif defined(__clang__)
#define CRUBIT_INTERNAL_NO_SANITIZE_CFI [[gnu::no_sanitize("cfi")]]
#else
#define CRUBIT_INTERNAL_NO_SANITIZE_CFI
#endif

// NOLINTBEGIN(google-explicit-constructor)
namespace rs {

template <typename Sig>
class Fn;

namespace internal {

struct FnPayload {
  void* data;
  void (*invoker)();
  void (*destroyer)(void*);
};

inline void NoOpDestroyer(void*) noexcept {}

template <typename R, typename F, typename... Args>
R FnInvokeHelper(F&& f, Args&&... args) {
  if constexpr (::std::is_void_v<R>) {
    ::std::invoke(::std::forward<F>(f), ::std::forward<Args>(args)...);
  } else {
    return ::std::invoke(::std::forward<F>(f), ::std::forward<Args>(args)...);
  }
}

// An owned Rust callable: the pointer returned by
// `crubit_support::bridge::RustCallable::into_raw`, which points to a
// `RustCallableHeader` followed by the callable.
struct RustCallable {
  void* data;
};

// Layout-compatible with the header of `crubit_support::bridge::RustCallable`.
struct RustCallableHeader {
  // `Ret(void* data, Args... args)`, where each argument and the return value
  // is passed as described by `kPassedToRustByValue`.
  void (*invoker)();
  void (*destroyer)(void* data);
};

// Whether a value of type `T` is passed to (or returned from) the invoker of a
// Rust callable by value. Any other argument is passed as a `T*` that Rust
// takes the value out of, and any other return value is written to a `T*`
// that is passed as the last argument.
//
// Crubit-generated bindings make the same decision when they generate the
// invoker, and `static_assert` that the two agree.
template <typename T>
inline constexpr bool kPassedToRustByValue =
    ::std::is_arithmetic_v<T> || ::std::is_pointer_v<T>;

// An argument of the invoker of a Rust callable.
template <typename T, bool = kPassedToRustByValue<T>>
class RustArg {
 public:
  using Abi = T*;
  explicit RustArg(T&& value) : slot_(::std::move(value)) {}
  Abi Get() { return slot_.Get(); }

 private:
  // Rust takes the value out of the slot, so it must not be destroyed here:
  // `Slot` has no destructor.
  ::crubit::Slot<T> slot_;
};

template <typename T>
class RustArg<T, true> {
 public:
  using Abi = T;
  explicit RustArg(T&& value) : value_(value) {}
  Abi Get() { return value_; }

 private:
  T value_;
};

// Calls a Rust function through a pointer.
//
// rustc does not yet emit the type hash that the control-flow integrity check
// of a C++ indirect call looks for in front of the callee, so the check is
// disabled for this call.
template <typename Ret, typename... T>
CRUBIT_INTERNAL_NO_SANITIZE_CFI Ret CallRustFnPtr(Ret (*f)(T...), T... args) {
  return f(args...);
}

// The `invoker` of an `rs::Fn<R(Args...)>` that owns a Rust callable.
template <typename R, typename... Args>
R InvokeRustCallable(void* data, Args... args) {
  auto* invoker = static_cast<RustCallableHeader*>(data)->invoker;
  if constexpr (::std::is_void_v<R> || kPassedToRustByValue<R>) {
    return CallRustFnPtr(
        reinterpret_cast<R (*)(void*, typename RustArg<Args>::Abi...)>(invoker),
        data, RustArg<Args>(::std::move(args)).Get()...);
  } else {
    ::crubit::Slot<R> ret;
    CallRustFnPtr(
        reinterpret_cast<void (*)(void*, typename RustArg<Args>::Abi..., R*)>(
            invoker),
        data, RustArg<Args>(::std::move(args)).Get()..., ret.Get());
    return ::std::move(ret).AssumeInitAndTakeValue();
  }
}

// The `destroyer` of an `rs::Fn` that owns a Rust callable.
inline void DestroyRustCallable(void* data) noexcept {
  CallRustFnPtr(static_cast<RustCallableHeader*>(data)->destroyer, data);
}

}  // namespace internal

// Non-const Fn: matches `Box<dyn FnMut(...)>`
template <typename R, typename... Args>
class Fn<R(Args...)> {
 public:
  constexpr Fn() noexcept = default;
  constexpr Fn(::std::nullptr_t) noexcept {}

  // Takes ownership of a Rust callable, without allocating. Used by
  // Crubit-generated bindings.
  explicit Fn(internal::RustCallable callable) noexcept
      : data_(callable.data),
        invoker_(&internal::InvokeRustCallable<R, Args...>),
        destroyer_(&internal::DestroyRustCallable) {}

  template <typename F>
    requires(!::std::is_same_v<::std::remove_cvref_t<F>, Fn> &&
             !::std::is_same_v<::std::remove_cvref_t<F>, ::std::nullptr_t> &&
             ::std::is_invocable_r_v<R, ::std::decay_t<F>&, Args...>)
  Fn(F&& f) {
    using DecayedF = ::std::decay_t<F>;
    data_ = new DecayedF(::std::forward<F>(f));
    invoker_ = [](void* data, Args... args) -> R {
      return internal::FnInvokeHelper<R>(*reinterpret_cast<DecayedF*>(data),
                                         ::std::forward<Args>(args)...);
    };
    destroyer_ = [](void* data) noexcept {
      delete reinterpret_cast<DecayedF*>(data);
    };
  }

  ~Fn() {
    if (data_ && destroyer_) {
      destroyer_(data_);
    }
  }

  Fn(const Fn&) = delete;
  Fn& operator=(const Fn&) = delete;

  Fn(Fn&& other) noexcept
      : data_(::std::exchange(other.data_, nullptr)),
        invoker_(::std::exchange(other.invoker_, nullptr)),
        destroyer_(::std::exchange(other.destroyer_, nullptr)) {}

  Fn& operator=(Fn&& other) noexcept {
    if (this != &other) {
      if (data_ && destroyer_) {
        destroyer_(data_);
      }
      data_ = ::std::exchange(other.data_, nullptr);
      invoker_ = ::std::exchange(other.invoker_, nullptr);
      destroyer_ = ::std::exchange(other.destroyer_, nullptr);
    }
    return *this;
  }

  explicit operator bool() const noexcept { return data_ != nullptr; }

  R operator()(Args... args) {
    return invoker_(data_, ::std::forward<Args>(args)...);
  }

  internal::FnPayload release_payload() && noexcept {
    internal::FnPayload p{
        data_,
        reinterpret_cast<void (*)()>(invoker_),
        destroyer_ ? destroyer_ : internal::NoOpDestroyer,
    };
    data_ = nullptr;
    invoker_ = nullptr;
    destroyer_ = nullptr;
    return p;
  }

 private:
  void* data_ = nullptr;
  R (*invoker_)(void*, Args...) = nullptr;
  void (*destroyer_)(void*) noexcept = nullptr;
};

// Const Fn: matches `Box<dyn Fn(...)>`
template <typename R, typename... Args>
class Fn<R(Args...) const> {
 public:
  constexpr Fn() noexcept = default;
  constexpr Fn(::std::nullptr_t) noexcept {}

  // Takes ownership of a Rust callable, without allocating. Used by
  // Crubit-generated bindings.
  explicit Fn(internal::RustCallable callable) noexcept
      : data_(callable.data),
        invoker_(&internal::InvokeRustCallable<R, Args...>),
        destroyer_(&internal::DestroyRustCallable) {}

  template <typename F>
    requires(!::std::is_same_v<::std::remove_cvref_t<F>, Fn> &&
             !::std::is_same_v<::std::remove_cvref_t<F>, ::std::nullptr_t> &&
             ::std::is_invocable_r_v<R, const ::std::decay_t<F>&, Args...>)
  Fn(F&& f) {
    using DecayedF = ::std::decay_t<F>;
    data_ = new DecayedF(::std::forward<F>(f));
    // NOTE: the parameter is `void*`, not `const void*`, so that this
    // function's CFI type id matches the signature that the generated Rust
    // thunk transmutes to (`extern "C" fn(*mut c_void, ...)`). Clang's
    // `-fsanitize-cfi-icall-generalize-pointers` preserves the pointee's
    // cv-qualifiers, so `const void*` and `void*` are *not* interchangeable
    // for CFI purposes.
    invoker_ = [](void* data, Args... args) -> R {
      return internal::FnInvokeHelper<R>(
          *reinterpret_cast<const DecayedF*>(const_cast<const void*>(data)),
          ::std::forward<Args>(args)...);
    };
    destroyer_ = [](void* data) noexcept {
      delete reinterpret_cast<DecayedF*>(data);
    };
  }

  ~Fn() {
    if (data_ && destroyer_) {
      destroyer_(data_);
    }
  }

  Fn(const Fn&) = delete;
  Fn& operator=(const Fn&) = delete;

  Fn(Fn&& other) noexcept
      : data_(::std::exchange(other.data_, nullptr)),
        invoker_(::std::exchange(other.invoker_, nullptr)),
        destroyer_(::std::exchange(other.destroyer_, nullptr)) {}

  Fn& operator=(Fn&& other) noexcept {
    if (this != &other) {
      if (data_ && destroyer_) {
        destroyer_(data_);
      }
      data_ = ::std::exchange(other.data_, nullptr);
      invoker_ = ::std::exchange(other.invoker_, nullptr);
      destroyer_ = ::std::exchange(other.destroyer_, nullptr);
    }
    return *this;
  }

  explicit operator bool() const noexcept { return data_ != nullptr; }

  R operator()(Args... args) const {
    return invoker_(data_, ::std::forward<Args>(args)...);
  }

  internal::FnPayload release_payload() && noexcept {
    internal::FnPayload p{
        data_,
        reinterpret_cast<void (*)()>(invoker_),
        destroyer_ ? destroyer_ : internal::NoOpDestroyer,
    };
    data_ = nullptr;
    invoker_ = nullptr;
    destroyer_ = nullptr;
    return p;
  }

 private:
  void* data_ = nullptr;
  R (*invoker_)(void*, Args...) = nullptr;
  void (*destroyer_)(void*) noexcept = nullptr;
};

// Rvalue-ref Fn: matches `Box<dyn FnOnce(...)>`
template <typename R, typename... Args>
class Fn<R(Args...) &&> {
 public:
  constexpr Fn() noexcept = default;
  constexpr Fn(::std::nullptr_t) noexcept {}

  // Takes ownership of a Rust callable, without allocating. Used by
  // Crubit-generated bindings.
  explicit Fn(internal::RustCallable callable) noexcept
      : data_(callable.data),
        invoker_(&internal::InvokeRustCallable<R, Args...>),
        destroyer_(&internal::DestroyRustCallable) {}

  template <typename F>
    requires(!::std::is_same_v<::std::remove_cvref_t<F>, Fn> &&
             !::std::is_same_v<::std::remove_cvref_t<F>, ::std::nullptr_t> &&
             ::std::is_invocable_r_v<R, ::std::decay_t<F> &&, Args...>)
  Fn(F&& f) {
    using DecayedF = ::std::decay_t<F>;
    data_ = new DecayedF(::std::forward<F>(f));
    invoker_ = [](void* data, Args... args) -> R {
      auto* typed_data = reinterpret_cast<DecayedF*>(data);
      if constexpr (::std::is_void_v<R>) {
        ::std::invoke(::std::move(*typed_data), ::std::forward<Args>(args)...);
      } else {
        return ::std::invoke(::std::move(*typed_data),
                             ::std::forward<Args>(args)...);
      }
    };
    destroyer_ = [](void* data) noexcept {
      delete reinterpret_cast<DecayedF*>(data);
    };
  }

  ~Fn() {
    if (data_ && destroyer_) {
      destroyer_(data_);
    }
  }

  Fn(const Fn&) = delete;
  Fn& operator=(const Fn&) = delete;

  Fn(Fn&& other) noexcept
      : data_(::std::exchange(other.data_, nullptr)),
        invoker_(::std::exchange(other.invoker_, nullptr)),
        destroyer_(::std::exchange(other.destroyer_, nullptr)) {}

  Fn& operator=(Fn&& other) noexcept {
    if (this != &other) {
      if (data_ && destroyer_) {
        destroyer_(data_);
      }
      data_ = ::std::exchange(other.data_, nullptr);
      invoker_ = ::std::exchange(other.invoker_, nullptr);
      destroyer_ = ::std::exchange(other.destroyer_, nullptr);
    }
    return *this;
  }

  explicit operator bool() const noexcept { return data_ != nullptr; }

  R operator()(Args... args) && {
    void* d = data_;
    auto inv = invoker_;
    auto dest = destroyer_;
    data_ = nullptr;
    invoker_ = nullptr;
    destroyer_ = nullptr;
    struct Cleanup {
      void* d;
      void (*dest)(void*) noexcept;
      ~Cleanup() {
        if (d && dest) dest(d);
      }
    } cleanup{d, dest};
    return inv(d, ::std::forward<Args>(args)...);
  }

  internal::FnPayload release_payload() && noexcept {
    internal::FnPayload p{
        data_,
        reinterpret_cast<void (*)()>(invoker_),
        destroyer_ ? destroyer_ : internal::NoOpDestroyer,
    };
    data_ = nullptr;
    invoker_ = nullptr;
    destroyer_ = nullptr;
    return p;
  }

 private:
  void* data_ = nullptr;
  R (*invoker_)(void*, Args...) = nullptr;
  void (*destroyer_)(void*) noexcept = nullptr;
};

}  // namespace rs
// NOLINTEND(google-explicit-constructor)

#undef CRUBIT_INTERNAL_NO_SANITIZE_CFI

#endif  // THIRD_PARTY_CRUBIT_SUPPORT_RS_STD_FN_H_
