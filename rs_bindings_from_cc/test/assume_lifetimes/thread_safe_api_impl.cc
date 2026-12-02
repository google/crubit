// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated Rust bindings for the following C++ target:
// //rs_bindings_from_cc/test/assume_lifetimes:thread_safe

#include "support/internal/cxx20_backports.h"
#include "support/internal/offsetof.h"
#include "support/internal/sizeof.h"

#include <cstddef>
#include <memory>

// Public headers of the C++ library being wrapped.
#include "rs_bindings_from_cc/test/assume_lifetimes/thread_safe.h"

#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wthread-safety-analysis"
#pragma clang diagnostic ignored "-Wdeprecated-declarations"

static_assert(CRUBIT_SIZEOF(class ThreadSafe) == 4);
static_assert(alignof(class ThreadSafe) == 4);

extern "C" void __rust_thunk___ZN10ThreadSafeC1Ei(class ThreadSafe* __this,
                                                  int value) {
  crubit::construct_at(__this, value);
}

extern "C" int __rust_thunk___ZNK10ThreadSafe3getEv(
    class ThreadSafe const* __this) {
  return __this->get();
}

static_assert((int (::ThreadSafe::*)() const) & ::ThreadSafe::get);

extern "C" int __rust_thunk___ZN10ThreadSafe13non_const_getEv(
    class ThreadSafe* __this) {
  return __this->non_const_get();
}

static_assert((int (::ThreadSafe::*)()) & ::ThreadSafe::non_const_get);

extern "C" class ThreadSafe* __rust_thunk___ZN10ThreadSafe8self_refEv(
    class ThreadSafe* __this) {
  return std::addressof(__this->self_ref());
}

static_assert((class ThreadSafe & (::ThreadSafe::*)()) &
              ::ThreadSafe::self_ref);

extern "C" class ThreadSafe const*
__rust_thunk___ZNK10ThreadSafe14const_self_refEv(
    class ThreadSafe const* __this) {
  return std::addressof(__this->const_self_ref());
}

static_assert((class ThreadSafe const& (::ThreadSafe::*)() const) &
              ::ThreadSafe::const_self_ref);

static_assert(CRUBIT_SIZEOF(class Holder) == 4);
static_assert(alignof(class Holder) == 4);

extern "C" void __rust_thunk___ZN6HolderC1Ei(class Holder* __this, int value) {
  crubit::construct_at(__this, value);
}

extern "C" class ThreadSafe* __rust_thunk___ZN6Holder11thread_safeEv(
    class Holder* __this) {
  return std::addressof(__this->thread_safe());
}

static_assert((class ThreadSafe & (::Holder::*)()) & ::Holder::thread_safe);

extern "C" class ThreadSafe const*
__rust_thunk___ZNK6Holder17const_thread_safeEv(class Holder const* __this) {
  return std::addressof(__this->const_thread_safe());
}

static_assert((class ThreadSafe const& (::Holder::*)() const) &
              ::Holder::const_thread_safe);

static_assert((class ThreadSafe & (*)(class ThreadSafe&)) & ::identity);

static_assert((class ThreadSafe const& (*)(class ThreadSafe const&)) &
              ::const_identity);

static_assert((class ThreadSafe & (*)()) & ::get_singleton);

static_assert((class ThreadSafe const& (*)()) & ::get_const_singleton);

#pragma clang diagnostic pop
